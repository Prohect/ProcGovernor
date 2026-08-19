//! Actuators for the v3 pool engine: the "do" half of the decide/do split.
//! Everything here executes select.rs decisions against Windows and records
//! the applied result in `PidState::placed`, which is what makes the next
//! loop's keep-pass a pure in-memory comparison with zero syscalls.
//!
//! Invariants:
//! - `placed` is updated ONLY after a successful SetThreadSelectedCpuSets, so
//!   a failed pin is retried next loop instead of being assumed applied.
//! - The original thread priority is captured once at first touch and is the
//!   restore target on demote and on tier1 -> tier2 transitions (tier 2 runs
//!   at original priority, design 3.1 rule 2).
//! - A priority that fails to set is still recorded as applied: the failure
//!   is almost always access rights (persistent), and retrying every loop
//!   would break the zero-syscall keep-pass. v2's promote is one-shot the
//!   same way; is_new_error still logs the failure once.
//! - dry-run reports the same decisions but performs no syscalls and mutates
//!   no placement state, so every loop presents a cold-start view.

use crate::{
    apply::ApplyConfigResult,
    collections::HashMap,
    config::format_cpu_indices,
    config3::{Pool, PrioPolicy},
    engine3::{
        select::{self, FreeCore, Tier},
        stats::{self, PidState, Placed},
    },
    logging::Operation,
    priority::ThreadPriority,
    winapi::{cpusetids_from_indices, indices_from_cpusetids},
};
use windows::Win32::{
    Foundation::HANDLE,
    System::Threading::{GetThreadPriority, SetThreadPriority, SetThreadSelectedCpuSets},
};

/// Desired cpuset for a placement: tier 1 pins its dealt slot set (flat
/// logical indices, already a subset of the free cores' filtered logicals by
/// select::place's contract), tier 2 floats over ALL free cores' logicals.
fn desired_ids(tier: &Tier, free: &[FreeCore]) -> Vec<u32> {
    match tier {
        Tier::Tier1(slots) => slots.clone(),
        Tier::Tier2 => free.iter().flat_map(|c| c.logicals.iter().copied()).collect(),
    }
}

/// The write handle to actuate through, preferring full access (v2 pattern).
/// None means prefetch managed to open the thread read-only at best; the open
/// failure was already logged there, so callers just skip.
fn write_handle(ts: &stats::TidState) -> Option<HANDLE> {
    let h = ts.handle.as_ref()?;
    if !h.w_handle.is_invalid() {
        Some(h.w_handle)
    } else if !h.w_limited_handle.is_invalid() {
        Some(h.w_limited_handle)
    } else {
        None
    }
}

fn read_handle(ts: &stats::TidState) -> Option<HANDLE> {
    let h = ts.handle.as_ref()?;
    Some(if h.r_handle.is_invalid() { h.r_limited_handle } else { h.r_handle })
}

/// Human-readable prio target for dry-run lines, where reading the thread's
/// current priority is avoided to keep dry-run free of even read syscalls on
/// the actuation path.
fn prio_desc(pool: &Pool, on_match: Option<Option<ThreadPriority>>) -> String {
    if let Some(Some(p)) = on_match {
        return p.as_str().to_string();
    }
    match pool.prio {
        PrioPolicy::Boost1 => "boost1".to_string(),
        PrioPolicy::None => "untouched".to_string(),
        PrioPolicy::Explicit(p) => p.as_str().to_string(),
    }
}

/// Executes one pool's placements. `placements` comes from select::place and
/// `delta_of` only feeds log lines. Threads already matching their desired
/// placement are skipped without a single syscall (keep-pass).
#[allow(clippy::too_many_arguments)]
pub fn apply_pool(
    pid: u32,
    name: &str,
    pool_idx: usize,
    pool: &Pool,
    free: &[FreeCore],
    placements: &[(u32, Tier)],
    delta_of: &HashMap<u32, u64>,
    state: &mut PidState,
    dry_run: bool,
    result: &mut ApplyConfigResult,
) {
    for &(tid, ref tier) in placements {
        let ids = desired_ids(tier, free);
        if ids.is_empty() {
            continue;
        }
        let delta = delta_of.get(&tid).copied().unwrap_or(0);
        let Some(ts) = state.threads.get_mut(&tid) else {
            continue;
        };
        let module = stats::module_of(pid, ts);
        let on_match = select::matched_on(&pool.on, &module);

        // Keep-pass: desired placement equals the applied one -> zero
        // syscalls. `placed` existing implies the original priority was
        // captured whenever the pool's policy can set one, so the tier-1
        // target is computable here without touching the OS.
        if let Some(placed) = state.placed.get(&tid) {
            let desired_prio = match tier {
                Tier::Tier1(_) => select::tier1_prio(pool, on_match, ts.original_priority.unwrap_or(ThreadPriority::None)),
                Tier::Tier2 => None,
            };
            if placed.tier == *tier && placed.applied_ids == ids && placed.prio_applied == desired_prio {
                continue;
            }
        }

        if dry_run {
            let change = match tier {
                Tier::Tier1(_) => format!(
                    "Thread {} -> (would promote t1 [{}], prio {}, cycles={}, start={})",
                    tid,
                    format_cpu_indices(&ids),
                    prio_desc(pool, on_match),
                    delta,
                    module
                ),
                Tier::Tier2 => format!(
                    "Thread {} -> (would float t2 [{}], prio untouched, cycles={}, start={})",
                    tid,
                    format_cpu_indices(&ids),
                    delta,
                    module
                ),
            };
            result.add_change(change);
            continue;
        }

        let Some(w_handle) = write_handle(ts) else {
            continue;
        };
        let cpuids = cpusetids_from_indices(&ids);
        if cpuids.is_empty() {
            continue;
        }
        if !unsafe { SetThreadSelectedCpuSets(w_handle, &cpuids) }.as_bool() {
            stats::log_win_error(pid, tid, name, "engine3 apply_pool", Operation::SetThreadSelectedCpuSets, result);
            continue;
        }
        let applied = indices_from_cpusetids(&cpuids);
        let change = match tier {
            Tier::Tier1(_) => format!(
                "Thread {} -> (promoted t1 [{}], cycles={}, start={})",
                tid,
                format_cpu_indices(&applied),
                delta,
                module
            ),
            Tier::Tier2 => format!(
                "Thread {} -> (promoted t2 [{}], cycles={}, start={})",
                tid,
                format_cpu_indices(&applied),
                delta,
                module
            ),
        };
        result.add_change(change);

        // Previous prio state matters for tier transitions: tier1 -> tier2
        // must restore the original priority (tier 2 floats at original).
        let had_prio = state.placed.get(&tid).and_then(|p| p.prio_applied);
        let mut prio_applied = had_prio;
        match tier {
            Tier::Tier1(_) => {
                let wants_prio = !matches!(pool.prio, PrioPolicy::None) || matches!(on_match, Some(Some(_)));
                if wants_prio && let Some(r_handle) = read_handle(ts) {
                    let cur_raw = unsafe { GetThreadPriority(r_handle) };
                    if cur_raw != 0x7FFFFFFF_i32 {
                        let cur = ThreadPriority::from_win_const(cur_raw);
                        // First touch: whatever the thread runs at now IS the
                        // original priority every later restore targets.
                        let orig = *ts.original_priority.get_or_insert(cur);
                        if let Some(target) = select::tier1_prio(pool, on_match, orig) {
                            prio_applied = Some(target);
                            if target != cur && target != ThreadPriority::None {
                                if unsafe { SetThreadPriority(w_handle, target.to_thread_priority_struct()) }.is_err() {
                                    stats::log_win_error(pid, tid, name, "engine3 apply_pool", Operation::SetThreadPriority, result);
                                } else {
                                    let action = if matches!(on_match, Some(Some(_))) || matches!(pool.prio, PrioPolicy::Explicit(_)) {
                                        "priority set"
                                    } else {
                                        "priority boosted"
                                    };
                                    result.add_change(format!("Thread {} -> ({}: {} -> {})", tid, action, cur.as_str(), target.as_str()));
                                }
                            }
                        }
                    }
                }
            }
            Tier::Tier2 => {
                prio_applied = None;
                if had_prio.is_some()
                    && let Some(orig) = ts.original_priority
                {
                    if unsafe { SetThreadPriority(w_handle, orig.to_thread_priority_struct()) }.is_err() {
                        stats::log_win_error(pid, tid, name, "engine3 apply_pool", Operation::SetThreadPriority, result);
                    } else {
                        result.add_change(format!("Thread {} -> (priority restored: {})", tid, orig.as_str()));
                    }
                }
            }
        }
        state.placed.insert(
            tid,
            Placed {
                pool_idx,
                tier: tier.clone(),
                applied_ids: ids,
                prio_applied,
            },
        );
    }
}

/// Executes one pool's demote diff: clear the cpuset and restore the original
/// priority. The recorded placement is dropped even when the clear fails
/// (mirrors v2 clearing pinned_cpu_set_ids on failure) so a persistent
/// failure is not retried forever.
pub fn apply_demotes(pid: u32, name: &str, demoted: &[u32], state: &mut PidState, dry_run: bool, result: &mut ApplyConfigResult) {
    for &tid in demoted {
        let module = state.threads.get(&tid).map(|ts| stats::module_of(pid, ts)).unwrap_or_default();
        if dry_run {
            result.add_change(format!("Thread {} -> (would demote, start={})", tid, module));
            continue;
        }
        let Some(ts) = state.threads.get_mut(&tid) else {
            state.placed.remove(&tid);
            continue;
        };
        let Some(w_handle) = write_handle(ts) else {
            state.placed.remove(&tid);
            continue;
        };
        if !unsafe { SetThreadSelectedCpuSets(w_handle, &[]) }.as_bool() {
            stats::log_win_error(pid, tid, name, "engine3 apply_demotes", Operation::SetThreadSelectedCpuSets, result);
        } else {
            result.add_change(format!("Thread {} -> (demoted, start={})", tid, module));
        }
        let had_prio = state.placed.get(&tid).and_then(|p| p.prio_applied);
        state.placed.remove(&tid);
        if had_prio.is_some()
            && let Some(orig) = ts.original_priority
        {
            if unsafe { SetThreadPriority(w_handle, orig.to_thread_priority_struct()) }.is_err() {
                stats::log_win_error(pid, tid, name, "engine3 apply_demotes", Operation::SetThreadPriority, result);
            } else {
                result.add_change(format!("Thread {} -> (priority restored: {})", tid, orig.as_str()));
            }
        }
    }
}
