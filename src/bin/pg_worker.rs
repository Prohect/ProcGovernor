//! pg_worker: a configurable busy-thread generator for end-to-end testing of
//! the v3 pool engine (DESIGN_V3.md section 3).
//!
//! Why this tool exists: external stress tools (CPUSTRES et al.) can generate
//! CPU load, but they cannot REPORT the OS scheduler state a governor applies
//! to them - selected cpu sets, boosted thread priority, ideal processor,
//! per-thread cycle deltas. The e2e test cross-checks the governor's log
//! ("this is what I set") against this tool's self-report ("this is what the
//! OS actually has me at"), so only a self-reporting generator can prove the
//! whole decide -> actuate pipeline on live threads.
//!
//! Load model: each worker thread runs 10ms duty windows - spin for duty% of
//! the window, sleep the rest. 10ms is long enough that delta-cycle ratios
//! between duty levels are unambiguous at the governor's 1s polling interval,
//! and short enough that a 100%-duty thread reads as "always on". The timer
//! resolution is raised to 0.5ms at startup so the short window sleeps do not
//! stretch to the 15.6ms default and collapse the duty ratios.
//!
//! CLI: -spec <threads>   e.g. `2x100,2x50,2x10` (count x duty%)
//!      -flip <sec>      after N sec, rotate duty assignments by half the
//!                       thread count (hot threads go cold, cold go hot -
//!                       exercises the governor's demote/re-promote path)
//!      -run <sec>       total runtime, then exit (omission = run forever)
//!      -report <ms>     self-report interval (default 2000)

use proc_governor::{
    config::format_cpu_indices,
    priority::ThreadPriority,
    winapi::{cpuset_group_and_indices, get_thread_ideal_processor_ex, indices_from_cpusetids},
};
use std::{
    hint::black_box,
    sync::atomic::{AtomicU32, Ordering},
    thread::{sleep, spawn},
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::HANDLE,
    System::Threading::{
        GetCurrentProcess, GetCurrentProcessorNumber, GetCurrentThreadId, GetProcessAffinityMask, GetThreadPriority, GetThreadSelectedCpuSets,
        OpenThread, THREAD_QUERY_INFORMATION, THREAD_QUERY_LIMITED_INFORMATION,
    },
    System::WindowsProgramming::QueryThreadCycleTime,
};

/// Duty window length. Fixed (not a CLI knob) because the governor-facing
/// reasoning above is calibrated around it.
const WINDOW: Duration = Duration::from_millis(10);

/// Per-thread state shared with the reporter. Atomics only, so the reporter
/// never blocks a hot thread; `cur_cpu` is sampled once per duty window by
/// the worker itself (a governor pin must be observable in the thread's OWN
/// execution site, which is the ground truth cross-check).
struct Slot {
    tid: AtomicU32,
    duty: AtomicU32,
    /// Last sampled GetCurrentProcessorNumber; u32::MAX = not sampled yet.
    cur_cpu: AtomicU32,
}

struct Args {
    duties: Vec<u32>,
    flip: Option<u64>,
    run: Option<u64>,
    report_ms: u64,
}

fn parse_args() -> Args {
    let argv: Vec<String> = std::env::args().collect();
    let mut spec = String::new();
    let mut flip = None;
    let mut run = None;
    let mut report_ms = 2000u64;
    let mut i = 1;
    while i < argv.len() {
        match argv[i].as_str() {
            "-spec" if i + 1 < argv.len() => {
                spec = argv[i + 1].clone();
                i += 1;
            }
            "-flip" if i + 1 < argv.len() => {
                flip = argv[i + 1].parse().ok();
                i += 1;
            }
            "-run" if i + 1 < argv.len() => {
                run = argv[i + 1].parse().ok();
                i += 1;
            }
            "-report" if i + 1 < argv.len() => {
                report_ms = argv[i + 1].parse().unwrap_or(2000).max(50);
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    let mut duties = Vec::new();
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((count, duty)) = part.split_once('x') else {
            eprintln!("bad -spec item '{part}' (want <count>x<duty%>)");
            std::process::exit(2);
        };
        let (Ok(count), Ok(duty)) = (count.parse::<usize>(), duty.parse::<u32>()) else {
            eprintln!("bad -spec item '{part}' (want <count>x<duty%>)");
            std::process::exit(2);
        };
        if duty > 100 {
            eprintln!("bad -spec item '{part}' (duty must be 0-100)");
            std::process::exit(2);
        }
        duties.extend(std::iter::repeat_n(duty, count));
    }
    if duties.is_empty() {
        eprintln!("usage: pg_worker -spec 2x100,2x50,2x10 [-flip sec] [-run sec] [-report ms]");
        std::process::exit(2);
    }
    Args {
        duties,
        flip,
        run,
        report_ms,
    }
}

fn ts() -> String {
    chrono::Local::now().format("%H:%M:%S%.3f").to_string()
}

/// Busy-wait for `d` on an LCG whose state passes through black_box every
/// step, so the loop is real retired work the optimizer cannot delete and
/// QueryThreadCycleTime sees the cycles.
fn burn(d: Duration) {
    if d.is_zero() {
        return;
    }
    let start = Instant::now();
    let mut x = black_box(0x9E3779B97F4A7C15u64);
    while start.elapsed() < d {
        x = black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407));
    }
    black_box(x);
}

fn worker_main(slot: &Slot, run_until: Option<Instant>) {
    slot.tid.store(unsafe { GetCurrentThreadId() }, Ordering::Release);
    loop {
        let duty = slot.duty.load(Ordering::Relaxed);
        let window_start = Instant::now();
        burn(WINDOW.mul_f64(f64::from(duty) / 100.0));
        if duty < 100 {
            // 100% duty = pure spin: no sleep at all, so the governor's
            // cycle delta for this thread is dominated by real work.
            let spent = window_start.elapsed();
            if spent < WINDOW {
                sleep(WINDOW - spent);
            }
        }
        slot.cur_cpu.store(unsafe { GetCurrentProcessorNumber() }, Ordering::Relaxed);
        if run_until.is_some_and(|u| Instant::now() >= u) {
            break;
        }
    }
}

/// Reads one thread's selected cpu sets as flat logical indices, reusing the
/// lib's GetSystemCpuSetInformation enumeration so the printed indices live
/// in exactly the same index space as the governor's log lines and configs.
fn selected_cpusets(h: HANDLE) -> String {
    let mut count = 0u32;
    // Mirroring apply.rs's GetProcessDefaultCpuSets probe: a successful
    // None-buffer call means "no sets selected".
    if unsafe { GetThreadSelectedCpuSets(h, None, &mut count) }.as_bool() || count == 0 {
        return "[]".to_string();
    }
    let mut ids = vec![0u32; count as usize];
    if !unsafe { GetThreadSelectedCpuSets(h, Some(&mut ids), &mut count) }.as_bool() {
        return "[?]".to_string();
    }
    let indices = indices_from_cpusetids(&ids);
    if indices.is_empty() {
        "[]".to_string()
    } else {
        format!("[{}]", format_cpu_indices(&indices))
    }
}

/// Maps an ideal PROCESSOR_NUMBER to the flat logical index space via the
/// same enumeration the lib uses; None when the pair is not found.
fn ideal_flat_index(h: HANDLE, group_and_indices: &[(u16, u8)]) -> Option<u32> {
    let pn = get_thread_ideal_processor_ex(h).ok()?;
    group_and_indices
        .iter()
        .position(|&(g, n)| g == pn.Group && n == pn.Number)
        .map(|p| p as u32)
}

fn main() {
    let args = parse_args();
    let n = args.duties.len();

    // 0.5ms timer resolution (5000 x 100ns units): without it, short window
    // sleeps round up to the 15.6ms default and a 50%-duty thread would
    // actually run ~40% hot, muddying the entry/keep threshold math.
    let mut current_res = 0u32;
    let status = unsafe { ntapi::ntexapi::NtSetTimerResolution(5000, 1, &mut current_res) };
    println!(
        "[{}] pid={} spec_threads={} timer_resolution=0.5ms ntstatus=0x{:08X} (previous {}x100ns)",
        ts(),
        std::process::id(),
        n,
        status,
        current_res
    );

    // Printed once at start: the pool cpus in the test configs are filtered
    // by THIS mask in the governor, so the log must record what it was.
    let (mut proc_mask, mut sys_mask) = (0usize, 0usize);
    let _ = unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut proc_mask, &mut sys_mask) };
    println!(
        "[{}] affinity=0x{:X} system=0x{:X} duties={:?} flip={:?} run={:?}",
        ts(),
        proc_mask,
        sys_mask,
        args.duties,
        args.flip,
        args.run
    );

    // Leaked so workers get plain references with no Arc/lock on the hot path.
    let slots: &'static [Slot] = Box::leak(
        args.duties
            .iter()
            .map(|&d| Slot {
                tid: AtomicU32::new(0),
                duty: AtomicU32::new(d),
                cur_cpu: AtomicU32::new(u32::MAX),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );

    let start = Instant::now();
    let run_until = args.run.map(|s| start + Duration::from_secs(s));
    let flip_at = args.flip.map(|s| start + Duration::from_secs(s));

    let mut join = Vec::with_capacity(n);
    for slot in slots {
        join.push(spawn(move || worker_main(slot, run_until)));
    }

    // Wait for tid registration so the first report is complete; bounded so a
    // spawn failure cannot hang the test harness.
    for _ in 0..500 {
        if slots.iter().all(|s| s.tid.load(Ordering::Acquire) != 0) {
            break;
        }
        sleep(Duration::from_millis(10));
    }

    // Reporter state (main thread only, hence plain maps, no sharing).
    let group_and_indices = cpuset_group_and_indices();
    let mut handles: Vec<Option<HANDLE>> = vec![None; n];
    let mut last_cycles = vec![0u64; n];
    let mut flipped = false;

    loop {
        let now = Instant::now();
        if !flipped && flip_at.is_some_and(|f| now >= f) {
            // Rotate by half the thread count: for symmetric specs (the
            // demote/re-promote scenario) this swaps every hot thread with a
            // cold one, the strongest possible placement-change signal.
            let rot = (n / 2).max(1);
            for (i, slot) in slots.iter().enumerate() {
                slot.duty.store(args.duties[(i + rot) % n], Ordering::Relaxed);
            }
            println!("[{}] flip: duties rotated by {} -> hot/cold swapped", ts(), rot);
            flipped = true;
        }

        for (i, slot) in slots.iter().enumerate() {
            let tid = slot.tid.load(Ordering::Acquire);
            if tid == 0 {
                continue;
            }
            // Own-process threads open fine without elevation; cache the
            // handle (reopening every tick would drown the report in opens).
            let h = match &mut handles[i] {
                Some(h) => *h,
                slot_h => {
                    let opened = unsafe { OpenThread(THREAD_QUERY_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION, false, tid) }.ok();
                    match opened {
                        Some(h) => slot_h.insert(h).to_owned(),
                        None => {
                            println!("[{}] tid={:>6} OpenThread failed", ts(), tid);
                            continue;
                        }
                    }
                }
            };
            let prio_raw = unsafe { GetThreadPriority(h) };
            let prio = ThreadPriority::from_win_const(prio_raw).as_str();
            let cpuset = selected_cpusets(h);
            let ideal = ideal_flat_index(h, &group_and_indices).map_or("?".to_string(), |v| v.to_string());
            let cur = slot.cur_cpu.load(Ordering::Relaxed);
            let cur = if cur == u32::MAX { "-".to_string() } else { cur.to_string() };
            let mut cycles = 0u64;
            let dcycles = if unsafe { QueryThreadCycleTime(h, &mut cycles) }.is_ok() {
                let d = cycles.saturating_sub(last_cycles[i]);
                last_cycles[i] = cycles;
                d.to_string()
            } else {
                "?".to_string()
            };
            println!(
                "[{}] tid={:>6} duty={:>3} prio={}({}) cpuset={} ideal={} cur={} dcycles={}",
                ts(),
                tid,
                slot.duty.load(Ordering::Relaxed),
                prio_raw,
                prio,
                cpuset,
                ideal,
                cur,
                dcycles
            );
        }

        if run_until.is_some_and(|u| now >= u) {
            break;
        }
        sleep(Duration::from_millis(args.report_ms));
    }

    for h in join {
        let _ = h.join();
    }
    println!("[{}] pg_worker exiting", ts());
}
