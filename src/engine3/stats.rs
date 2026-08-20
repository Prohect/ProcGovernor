//! Engine runtime state: per-pid/per-tid bookkeeping (handles, cycle
//! counters, hysteresis streaks, current placements), the cycle prefetch that
//! feeds the decision core, and the track=N exit report. This is the stateful
//! edge of engine3; all decisions live in select.rs.

use crate::{
    apply::ApplyConfigResult,
    collections::{HashMap, HashSet},
    config3::Hysteresis,
    engine3::select::Tier,
    error_codes::error_from_code_win32,
    logging::{Operation, is_new_error, log_message},
    priority::ThreadPriority,
    scheduler::{format_100ns, format_filetime},
    winapi::{
        ThreadHandle, drop_module_cache, get_cpu_set_information, get_thread_handle, get_thread_start_address, resolve_address_to_module,
    },
};
use ntapi::ntexapi::SYSTEM_THREAD_INFORMATION;
use std::cmp::Reverse;
use windows::Win32::{Foundation::GetLastError, System::WindowsProgramming::QueryThreadCycleTime};

#[derive(Debug)]
pub struct Engine {
    pub pids: HashMap<u32, PidState>,
    /// Global hysteresis defaults (@entry/@keep/@streak); per-pool overrides
    /// win where present (design 3 pool key `hyst`).
    pub hyst: Hysteresis,
}

impl Engine {
    pub fn new(hyst: Hysteresis) -> Self {
        Self {
            pids: HashMap::default(),
            hyst,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.pids.is_empty()
    }

    pub fn reset_alive(&mut self) {
        self.pids.values_mut().for_each(|s| s.alive = false);
    }

    /// Marks a pid alive, creating its state on first sight. Pool/streak maps
    /// are created lazily so track-only rules never pay for them.
    pub fn set_alive(&mut self, pid: u32) -> &mut PidState {
        let s = self.pids.entry(pid).or_insert_with(PidState::new);
        s.alive = true;
        s
    }

    /// set_alive without creation: non-grade loops must not invent state for
    /// pids that were never applied (mirrors v2's guarded set_alive).
    pub fn touch_alive(&mut self, pid: u32) {
        if let Some(s) = self.pids.get_mut(&pid) {
            s.alive = true;
        }
    }

    pub fn set_tracking(&mut self, pid: u32, track: u32, name: &str) {
        let s = self.pids.entry(pid).or_insert_with(PidState::new);
        s.track = track;
        s.name = name.to_string();
    }

    /// Removes a process: closes thread handles, drops the module cache, and
    /// prints the track=N report first (it needs both). Report format is a
    /// verbatim port of v2's PrimeThreadScheduler::drop_process_by_pid.
    pub fn drop_process_by_pid(&mut self, pid: u32) {
        let Some(state) = self.pids.remove(&pid) else {
            return;
        };
        if state.track != 0 {
            let x = state.track as usize;
            let mut threads: Vec<(&u32, &TidState)> = state.threads.iter().collect();
            threads.sort_unstable_by_key(|(_, ts)| Reverse(ts.last_cycles));
            let mut report = format!("Process {} ({}) exited. Top {} threads by CPU cycles:\n", state.name, pid, x);
            for (i, (tid, ts)) in threads.into_iter().take(x).enumerate() {
                let module_name = resolve_address_to_module(pid, ts.start_address);
                report.push_str(&format!(
                    "  [{}] TID: {} | Cycles: {} | StartAddress: 0x{:X} ({})\n",
                    i + 1,
                    tid,
                    ts.last_cycles,
                    ts.start_address,
                    module_name
                ));
                if let Some(info) = &ts.last_info {
                    let kernel_time = unsafe { *info.KernelTime.QuadPart() };
                    let user_time = unsafe { *info.UserTime.QuadPart() };
                    let create_time = unsafe { *info.CreateTime.QuadPart() };
                    report.push_str(&format!("    KernelTime: {}\n", format_100ns(kernel_time)));
                    report.push_str(&format!("    UserTime: {}\n", format_100ns(user_time)));
                    report.push_str(&format!("    CreateTime: {}\n", format_filetime(create_time)));
                    report.push_str(&format!("    WaitTime: {}\n", info.WaitTime));
                    report.push_str(&format!(
                        "    ClientId: PID {:?}, TID {:?}\n",
                        info.ClientId.UniqueProcess, info.ClientId.UniqueThread
                    ));
                    report.push_str(&format!("    Priority: {}\n", info.Priority));
                    report.push_str(&format!("    BasePriority: {}\n", info.BasePriority));
                    report.push_str(&format!("    ContextSwitches: {}\n", info.ContextSwitches));
                    report.push_str(&format!("    ThreadState: {}\n", info.ThreadState));
                    report.push_str(&format!("    WaitReason: {}\n", info.WaitReason));
                }
            }
            log_message(&report);
        }
        drop_module_cache(pid);
        // TidState handles close themselves via ThreadHandle's Drop.
        drop(state);
    }

    /// End-of-run sweep: with bounded -loop runs tracked pids usually
    /// outlive the loop, so shutdown is the only place their track=N report
    /// can be observed (v2 only reports on process death).
    pub fn shutdown_reports(&mut self) {
        let pids: Vec<u32> = self.pids.keys().copied().collect();
        for pid in pids {
            self.drop_process_by_pid(pid);
        }
    }
}

#[derive(Debug)]
pub struct PidState {
    pub alive: bool,
    pub name: String,
    pub track: u32,
    pub threads: HashMap<u32, TidState>,
    /// tid -> current applied placement (only after a successful pin).
    pub placed: HashMap<u32, Placed>,
    /// Hysteresis streaks per pool index; per (pid, pool) so one pool's idle
    /// phase cannot reset another pool's streaks (v2 bug 1, fixed by
    /// construction through scoping).
    pub streaks: HashMap<usize, HashMap<u32, u8>>,
    /// Applied ideal hints per ideal-rule index (design 4). Independent of
    /// `placed`: an ideal hint is a soft dispatcher nudge that may target
    /// pool-pinned threads (e.g. preferred core inside a pinned set).
    pub ideal_assigned: HashMap<usize, HashMap<u32, crate::engine3::ideal::IdealAssign>>,
    /// Hysteresis streaks per ideal-rule index, same scoping as pools.
    pub ideal_streaks: HashMap<usize, HashMap<u32, u8>>,
    /// Dedup for "pool found zero free cores" logs (pool indices); cleared on
    /// config reload together with the rest of the pid state.
    starved_logged: HashSet<usize>,
}

impl PidState {
    fn new() -> Self {
        Self {
            alive: true,
            name: String::new(),
            track: 0,
            threads: HashMap::default(),
            placed: HashMap::default(),
            streaks: HashMap::default(),
            ideal_assigned: HashMap::default(),
            ideal_streaks: HashMap::default(),
            starved_logged: HashSet::default(),
        }
    }

    /// Logs a pool that found zero free cores, once per pool until the next
    /// config reload resets the engine.
    pub fn log_starved_once(&mut self, pid: u32, pool_idx: usize, name: &str, declared: usize) {
        if self.starved_logged.insert(pool_idx) {
            log_message(&format!(
                "{} ({}): pool #{} found no free cores (all {} declared core(s) claimed by earlier pools or excluded by affinity); skipping",
                name, pid, pool_idx, declared
            ));
        }
    }
}

/// A placement that was successfully applied to the OS. `applied_ids` +
/// `prio_applied` together define "desired == current", which is what makes
/// keep-pass zero-syscall.
#[derive(Debug)]
pub struct Placed {
    pub pool_idx: usize,
    pub tier: Tier,
    pub applied_ids: Vec<u32>,
    /// The priority we last set (tier 1 only); None = untouched.
    pub prio_applied: Option<ThreadPriority>,
}

pub struct TidState {
    /// None = not opened yet.
    pub handle: Option<ThreadHandle>,
    pub start_address: usize,
    pub last_cycles: u64,
    pub cached_cycles: u64,
    pub last_total_time: i64,
    pub cached_total_time: i64,
    /// Original thread priority, captured at first touch; restored on demote.
    pub original_priority: Option<ThreadPriority>,
    /// Last snapshot row, kept for the track=N exit report.
    pub last_info: Option<SYSTEM_THREAD_INFORMATION>,
}

impl TidState {
    fn new() -> Self {
        Self {
            handle: None,
            start_address: 0,
            last_cycles: 0,
            cached_cycles: 0,
            last_total_time: 0,
            cached_total_time: 0,
            original_priority: None,
            last_info: None,
        }
    }
}

// SYSTEM_THREAD_INFORMATION (last_info) has no Debug impl, so TidState gets a
// manual one that skips it; the field only feeds the track=N report anyway.
impl std::fmt::Debug for TidState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TidState")
            .field("start_address", &self.start_address)
            .field("last_cycles", &self.last_cycles)
            .field("original_priority", &self.original_priority)
            .finish_non_exhaustive()
    }
}

/// Prefetches cycle counters for the threads worth measuring (mirror of v2's
/// prefetch_all_thread_cycles): top threads by kernel+user time delta, capped
/// at ~2x the logical cpu count, plus every currently-placed thread so a
/// placed thread that fell out of the top set can still be keep-passed or
/// demoted on real numbers instead of an implicit delta of 0.
pub fn prefetch_cycles(
    pid: u32,
    name: &str,
    threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    state: &mut PidState,
    result: &mut ApplyConfigResult,
) {
    let mut tid_with_delta_times: Vec<(u32, i64)> = threads_map
        .iter()
        .map(|(tid, thread)| {
            let total = unsafe { thread.KernelTime.QuadPart() + thread.UserTime.QuadPart() };
            let ts = state.threads.entry(*tid).or_insert_with(TidState::new);
            ts.cached_total_time = total;
            if state.track != 0 {
                ts.last_info = Some(*thread);
            }
            (*tid, total - ts.last_total_time)
        })
        .collect();
    if tid_with_delta_times.is_empty() {
        return;
    }
    // Dead-thread cleanup: drop handles and forget placements/streaks of tids
    // that no longer exist (there is nothing to restore through a dead
    // handle, so placed entries simply vanish).
    state.threads.retain(|tid, ts| {
        let alive = threads_map.contains_key(tid);
        if !alive {
            drop(ts.handle.take());
        }
        alive
    });
    state.placed.retain(|tid, _| threads_map.contains_key(tid));
    for streaks in state.streaks.values_mut() {
        streaks.retain(|tid, _| threads_map.contains_key(tid));
    }

    tid_with_delta_times.sort_unstable_by_key(|(_, delta)| Reverse(*delta));
    let cap = get_cpu_set_information().lock().unwrap().len() * 2;
    let mut picked: Vec<u32> = tid_with_delta_times.into_iter().take(cap).map(|(tid, _)| tid).collect();
    for &tid in state.placed.keys() {
        if !picked.contains(&tid) {
            picked.push(tid);
        }
    }

    for tid in picked {
        let ts = state.threads.entry(tid).or_insert_with(TidState::new);
        if ts.handle.is_none() {
            match get_thread_handle(tid, pid, name) {
                Some(h) => ts.handle = Some(h),
                // get_thread_handle already logged the failure.
                None => continue,
            }
        }
        let Some(handle) = ts.handle.as_ref() else { continue };
        let r_handle = if handle.r_handle.is_invalid() {
            handle.r_limited_handle
        } else {
            handle.r_handle
        };
        if ts.start_address == 0 {
            ts.start_address = get_thread_start_address(r_handle);
        }
        let mut cycles: u64 = 0;
        if unsafe { QueryThreadCycleTime(r_handle, &mut cycles) }.is_ok() {
            ts.cached_cycles = cycles;
        } else {
            let error_code = unsafe { GetLastError().0 };
            if is_new_error(pid, tid, name, Operation::QueryThreadCycleTime, error_code) {
                result.add_error(format!(
                    "engine3 prefetch_cycles: [QUERY_THREAD_CYCLE_TIME][{}] {:>5}-{:>5}-{}",
                    error_from_code_win32(error_code),
                    pid,
                    tid,
                    name
                ));
            }
        }
    }
}

/// Commits the loop's measurements (cached -> last), v2's update_thread_stats
/// equivalent. Delta for the next loop is computed against these.
pub fn commit_stats(state: &mut PidState) {
    for ts in state.threads.values_mut() {
        if ts.cached_cycles > 0 {
            ts.last_cycles = ts.cached_cycles;
            ts.cached_cycles = 0;
        }
        if ts.cached_total_time > 0 {
            ts.last_total_time = ts.cached_total_time;
            ts.cached_total_time = 0;
        }
    }
}

/// Cycle deltas of all threads measured this loop.
pub fn measured_deltas(state: &PidState) -> Vec<(u32, u64)> {
    state
        .threads
        .iter()
        .filter_map(|(&tid, ts)| {
            if ts.cached_cycles > 0 {
                Some((tid, ts.cached_cycles.saturating_sub(ts.last_cycles)))
            } else {
                None
            }
        })
        .collect()
}

/// Convenience for call sites that only need the log string.
pub fn module_of(pid: u32, ts: &TidState) -> String {
    resolve_address_to_module(pid, ts.start_address).to_lowercase()
}

pub fn log_open_failure(pid: u32, tid: u32, name: &str, who: &str, start_address: usize, result: &mut ApplyConfigResult) {
    if is_new_error(pid, tid, name, Operation::OpenThread, 0) {
        result.add_error(format!(
            "{}: [GET_THREAD_HANDLE] Invalid handle {:>5}-{:>5}-{}-{}",
            who,
            pid,
            tid,
            name,
            resolve_address_to_module(pid, start_address)
        ));
    }
}

pub fn log_win_error(pid: u32, tid: u32, name: &str, who: &str, op: Operation, result: &mut ApplyConfigResult) {
    let error_code = unsafe { GetLastError().0 };
    // Operation is not Copy: render the name before is_new_error consumes it.
    let op_name = op_name(&op);
    if is_new_error(pid, tid, name, op, error_code) {
        result.add_error(format!(
            "{}: [{}][{}] {:>5}-{:>5}-{}",
            who,
            op_name,
            error_from_code_win32(error_code),
            pid,
            tid,
            name
        ));
    }
}

fn op_name(op: &Operation) -> &'static str {
    match op {
        Operation::SetThreadSelectedCpuSets => "SET_THREAD_SELECTED_CPU_SETS",
        Operation::SetThreadPriority => "SET_THREAD_PRIORITY",
        Operation::QueryThreadCycleTime => "QUERY_THREAD_CYCLE_TIME",
        _ => "OP",
    }
}

/// quiet helper for tests and callers that want the live tid set
pub fn live_tids(threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>) -> HashSet<u32> {
    threads_map.keys().copied().collect()
}
