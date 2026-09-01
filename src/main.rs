use proc_governor::{
    apply::{
        ApplyConfigResult, apply_affinity, apply_ideal_processors, apply_io_priority, apply_job_object_affinity, apply_memory_priority,
        apply_prime_threads, apply_priority, apply_process_default_cpuset, prefetch_all_thread_cycles, update_thread_stats,
    },
    cli::{CliArgs, parse_args, print_help, print_help_all},
    collections::{HashMap, HashSet, List, PENDING, PIDS},
    config::{
        ConfigResult, ProcessLevelConfig, ThreadLevelConfig, convert, hotreload_blacklist, hotreload_config, read_bleack_list, read_config,
        sort_and_group_config,
    },
    config3,
    engine3::{self, Engine},
    event_trace::EtwProcessMonitor,
    get_dust_bin_mod, get_fail_find_set, get_local_time, get_logger, get_logger_find, get_pid_map_fail_entry_set, get_use_console,
    job_object::JobObjectManager,
    log,
    logging::{log_message, log_process_find, log_pure_message, log_to_find, purge_fail_map},
    process::{PID_TO_PROCESS_MAP, ProcessEntry, ProcessSnapshot, SNAPSHOT_BUFFER},
    scheduler::PrimeThreadScheduler,
    topology,
    winapi::{
        drop_module_cache, enable_debug_privilege, enable_inc_base_priority_privilege, get_process_handle, is_affinity_unset,
        is_running_as_admin, request_uac_elevation, set_timer_resolution, terminate_child_processes,
    },
};

use chrono::{Local, TimeDelta};
use encoding_rs::Encoding;
use ntapi::ntexapi::SYSTEM_THREAD_INFORMATION;
use once_cell::unsync::OnceCell;
use std::{
    env,
    fs::{metadata, read_dir, read_to_string, write},
    io::Write,
    mem::size_of,
    process::Command,
    sync::mpsc::RecvTimeoutError,
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::CloseHandle,
    System::{
        Console::GetConsoleOutputCP,
        Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS},
        Threading::GetProcessAffinityMask,
    },
};

/// Applies process-level settings (one-shot per process).
/// Includes: priority, affinity (with thread ideal processor reset), CPU set, IO priority, memory priority.
fn apply_process_level<'a>(
    pid: u32,
    config: &ProcessLevelConfig,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    job_manager: &mut JobObjectManager,
    apply_configs: &mut ApplyConfigResult,
) {
    // Apply job object affinity BEFORE the process handle is dropped,
    // so the job assignment and soft affinity are applied in sequence
    // with the same valid process handle context.
    apply_job_object_affinity(pid, config, dry_run, job_manager, apply_configs);

    let Some(process_handle) = get_process_handle(pid, &config.name) else {
        return;
    };
    let mut current_mask: usize = 0;
    apply_priority(pid, config, dry_run, &process_handle, apply_configs);
    apply_affinity(pid, config, dry_run, &mut current_mask, &process_handle, threads, apply_configs);
    apply_process_default_cpuset(pid, config, dry_run, &process_handle, threads, apply_configs);
    apply_io_priority(pid, config, dry_run, &process_handle, apply_configs);
    apply_memory_priority(pid, config, dry_run, &process_handle, apply_configs);
    drop(process_handle);
}

/// Applies thread-level settings (every polling iteration).
/// Includes: prime thread scheduling, ideal processor assignment, cycle time tracking.
fn apply_thread_level<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    process: &'a ProcessEntry,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    apply_configs: &mut ApplyConfigResult,
) {
    if !config.prime_threads_cpus.is_empty()
        || !config.prime_threads_prefixes.is_empty()
        || !config.ideal_processor_rules.is_empty()
        || config.track_top_x_threads != 0
    {
        // Query current affinity mask for prime thread CPU filtering
        let mut current_mask: usize = 0;
        if (!config.prime_threads_cpus.is_empty())
            && let Some(process_handle) = get_process_handle(pid, &config.name)
        {
            let mut system_mask: usize = 0;
            let r_handle = process_handle.r_handle.unwrap_or(process_handle.r_limited_handle);
            let _ = unsafe { GetProcessAffinityMask(r_handle, &mut current_mask, &mut system_mask) };
        }
        drop_module_cache(pid);
        prime_core_scheduler.set_alive(pid);
        prefetch_all_thread_cycles(pid, config, threads, prime_core_scheduler, apply_configs);
        apply_prime_threads(
            pid,
            config,
            dry_run,
            &mut current_mask,
            process,
            threads,
            prime_core_scheduler,
            apply_configs,
        );
        apply_ideal_processors(pid, config, dry_run, threads, prime_core_scheduler, apply_configs);
        update_thread_stats(pid, prime_core_scheduler);
    }
}

/// assert(grade for process_level_config == grade for thread_level_config)
#[allow(clippy::too_many_arguments)]
fn apply_config(
    cli: &CliArgs,
    configs: &ConfigResult,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    job_manager: &mut JobObjectManager,
    process_level_applied: &mut smallvec::SmallVec<[u32; PIDS]>,
    thread_level_applied: &mut smallvec::SmallVec<[u32; PENDING]>,
    grade: &u32,
    pid: &u32,
    name: &&str,
    process_level_config: &ProcessLevelConfig,
    process: &ProcessEntry,
    runtime3: Option<&engine3::Runtime3>,
    ledger: Option<&engine3::ledger::CoreLedger>,
    engine3_state: &mut Engine,
) {
    let mut result = ApplyConfigResult::new();
    let threads_cache: OnceCell<HashMap<u32, SYSTEM_THREAD_INFORMATION>> = OnceCell::new();
    let threads = || threads_cache.get_or_init(|| process.get_threads());
    apply_process_level(*pid, process_level_config, &threads, cli.dry_run, job_manager, &mut result);
    if let Some(thread_level_config) = match configs.thread_level_configs.get(grade) {
        Some(thread_level_configs) => thread_level_configs.get(*name),
        None => None,
    } {
        apply_thread_level(
            *pid,
            thread_level_config,
            prime_core_scheduler,
            process,
            &threads,
            cli.dry_run,
            &mut result,
        );
        thread_level_applied.push(*pid);
    }
    // v3: thread-level dispatch goes to engine3 pools INSTEAD of the v2
    // prime/ideal path (DESIGN_V3.md step 4). The translated ConfigResult
    // carries no thread_level_configs for v3, so the block above never runs
    // for a v3 file. The guard mirrors the v2 one: a pid already applied in
    // this iteration must not be re-decided (cycle deltas would read as 0).
    if let (Some(rt), Some(lg)) = (runtime3, ledger)
        && !thread_level_applied.contains(pid)
        && let Some(rule) = rt.rule_for(name)
        && (!rule.pools.is_empty() || !rule.ideals.is_empty() || rule.track != 0)
    {
        engine3::apply_rule(*pid, name, rule, rt, lg, engine3_state, threads(), cli.dry_run, &mut result);
        thread_level_applied.push(*pid);
    }
    process_level_applied.push(*pid);
    log_apply_results(pid, &process_level_config.name, result);
}

fn log_apply_results(pid: &u32, name: &String, result: ApplyConfigResult) {
    if !result.is_empty() {
        for error in &result.errors {
            log_to_find(error);
        }
        if !result.changes.is_empty() {
            let first = format!("{:>5}::{}::{}", pid, name, result.changes[0]);
            log_message(&first);
            let padding = " ".repeat(first.len() - result.changes[0].len() + 10); //10 for time prefix, eg."[04:55:16]"
            for change in &result.changes[1..] {
                log_pure_message(&format!("{}{}", padding, change));
            }
        }
    }
}

/// Processes log files from -find mode to discover new processes.
///
/// Scans .find.log files for discovered processes, filters out known ones,
/// and uses Everything search (es.exe) to locate executable paths.
/// Results are written to a text file for manual review.
fn process_logs(configs: &ConfigResult, blacklist: &[String], logs_path: Option<&str>, output_file: Option<&str>) {
    *get_use_console!() = true;
    let logs_path = logs_path.unwrap_or("logs");
    let output_file = output_file.unwrap_or("new_processes_results.txt");

    let mut all_processes = HashSet::default();
    if let Ok(entries) = read_dir(logs_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(".find.log"))
                && let Ok(content) = read_to_string(&path)
            {
                for line in content.lines() {
                    if let Some(idx) = line.find("find ") {
                        let rest = &line[idx + 5..];
                        let proc = if let Some(space_idx) = rest.find(' ') {
                            &rest[..space_idx]
                        } else {
                            rest.trim()
                        };
                        if proc.ends_with(".exe") {
                            all_processes.insert(proc.to_lowercase());
                        }
                    }
                }
            }
        }
    }

    let in_any_grade = |p: &String| {
        configs
            .process_level_configs
            .values()
            .any(|grade_configs| grade_configs.contains_key(p))
            || configs
                .thread_level_configs
                .values()
                .any(|grade_configs| grade_configs.contains_key(p))
    };
    let new_processes: Vec<String> = all_processes
        .into_iter()
        .filter(|p| !in_any_grade(p) && !blacklist.contains(p))
        .collect();

    let mut output = String::new();
    let acp = unsafe { GetConsoleOutputCP() };
    let label = if acp == 936 { "gbk" } else { &format!("windows-{}", acp) };
    let encoding = Encoding::for_label_no_replacement(label.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    for proc in new_processes {
        output.push_str(&format!("Process: {}\n", proc));

        let escaped_proc = proc.replace(".", r"\.");
        let es_output = Command::new("es")
            .args(["-utf8-bom", "-r", &format!("^{}$", escaped_proc)])
            .output();
        match es_output {
            Ok(output_result) if output_result.status.success() => {
                let stdout = &output_result.stdout;

                let ansi_bytes = if stdout.starts_with(&[0xEF, 0xBB, 0xBF]) {
                    &stdout[3..]
                } else {
                    stdout
                };

                let (result, _, _) = encoding.decode(ansi_bytes);
                if !result.trim().is_empty() {
                    output.push_str("Found:\n");
                    for line in result.lines() {
                        output.push_str(&format!("  {}\n", line));
                    }
                } else {
                    output.push_str("Not found, result empty\n");
                }
            }
            _ => {
                output.push_str("Not found, es failed\n");
            }
        }
        output.push_str("---\n");
    }

    if let Err(e) = write(output_file, output) {
        log!("Failed to write output: {}", e);
    } else {
        log!("Results saved to {}", output_file);
    }
}

fn process_find(cli: &CliArgs, configs: &ConfigResult, blacklist: &[String]) -> Result<(), windows::core::Error> {
    let _: () = if cli.find_mode {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
            let mut pe32 = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snapshot, &mut pe32).is_ok() {
                loop {
                    let process_name =
                        String::from_utf16_lossy(&pe32.szExeFile[..pe32.szExeFile.iter().position(|&c| c == 0).unwrap_or(0)]).to_lowercase();

                    let in_configs = configs
                        .process_level_configs
                        .values()
                        .any(|grade_configs| grade_configs.contains_key(&process_name))
                        || configs
                            .thread_level_configs
                            .values()
                            .any(|grade_configs| grade_configs.contains_key(&process_name));
                    if !get_fail_find_set!().contains(&process_name)
                        && !in_configs
                        && !blacklist.contains(&process_name)
                        && is_affinity_unset(pe32.th32ProcessID, process_name.as_str())
                    {
                        log_process_find(&process_name);
                    }
                    if Process32NextW(snapshot, &mut pe32).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snapshot);
        }
    };
    Ok(())
}

fn main() -> windows::core::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut cli = CliArgs::new();
    parse_args(&args, &mut cli)?; // typical cli args: -config config.ini -interval 16000 -resolution 5110
    if cli.help_mode {
        print_help();
        return Ok(());
    }
    if cli.help_all_mode {
        print_help_all();
        return Ok(());
    }
    if cli.convert_mode {
        convert(cli.in_file_name, cli.out_file_name);
        return Ok(());
    }
    if cli.migrate_mode {
        // v2 -> v3 file translation; the v2 runtime is untouched (step 3).
        config3::migrate(cli.in_file_name, cli.out_file_name);
        return Ok(());
    }
    if cli.autogroup_mode {
        sort_and_group_config(cli.in_file_name, cli.out_file_name);
        return Ok(());
    }
    if cli.topology_mode {
        // pure info tool: runs before config load, elevation, and privileges
        topology::print_report();
        return Ok(());
    }
    if cli.validate_mode && config3::is_v3_file(&cli.config_file_name) {
        // v3 configs are only parsed and reported here; the engine does not
        // consume them yet (DESIGN_V3.md step 4).
        config3::validate_file(&cli.config_file_name);
        return Ok(());
    }

    *get_dust_bin_mod!() = cli.skip_log_before_elevation;
    // v3 files take the engine3 path: engine3::load parses, reports, and
    // translates process-level fields into the legacy ConfigResult, while
    // thread-level work is dispatched to engine3 pools in the loop. The v2
    // parser never sees a v3 file (and vice versa).
    let mut runtime3: Option<engine3::Runtime3> = None;
    let mut configs = if config3::is_v3_file(&cli.config_file_name) {
        match engine3::load(&cli.config_file_name) {
            Ok(loaded) => {
                runtime3 = Some(loaded.runtime);
                loaded.configs
            }
            // load already printed the parse report; validate_mode for v3
            // returned even earlier.
            Err(_) => return Ok(()),
        }
    } else {
        let configs = read_config(&cli.config_file_name);
        configs.print_report();
        if !configs.errors.is_empty() || cli.validate_mode {
            return Ok(());
        }
        configs
    };
    let mut blacklist = if let Some(ref bf) = cli.blacklist_file_name {
        read_bleack_list(bf).unwrap_or_default()
    } else {
        Vec::new()
    };
    if cli.process_logs_mode {
        process_logs(&configs, &blacklist, cli.in_file_name.as_deref(), cli.out_file_name.as_deref());
        return Ok(());
    }

    let mut last_config_mod_time = metadata(&cli.config_file_name).and_then(|m| m.modified()).ok();
    let mut last_blacklist_mod_time = cli
        .blacklist_file_name
        .as_ref()
        .and_then(|bf| metadata(bf).and_then(|m| m.modified()).ok());
    let is_config_empty = configs.process_level_configs.is_empty() && configs.thread_level_configs.is_empty();
    let is_blacklist_empty = blacklist.is_empty();
    if is_config_empty && is_blacklist_empty && !cli.find_mode {
        log!("not config, find mode not enabled, exiting");
        return Ok(());
    }

    enable_debug_privilege(cli.no_debug_priv);
    enable_inc_base_priority_privilege(cli.no_inc_base_priority);
    set_timer_resolution(&cli);
    log!("Affinity Service started with time interval: {}", cli.interval_ms);
    if !is_running_as_admin() {
        if cli.no_uac {
            log!("Not running as administrator. UAC elevation disabled by -noUAC flag.");
            log!("Warning: May not be able to manage all processes without admin privileges.");
        } else {
            log!("Not running as administrator. Requesting UAC elevation...");
            match request_uac_elevation(*get_use_console!()) {
                Ok(_) => {}
                Err(e) => {
                    log!("Failed to request elevation: {}, may not manage all processes", e);
                }
            }
        }
    }
    terminate_child_processes();
    *get_dust_bin_mod!() = false;

    let (event_trace_monitor, event_trace_receiver) = if !(cli.no_etw) {
        match EtwProcessMonitor::start() {
            Err(e) => {
                log!("ETW process monitor failed to start: {} (falling back to polling only)", e);
                (None, None)
            }
            Ok((monitor, rx)) => {
                log!("ETW process monitor started (reactive process detection enabled)");
                (Some(monitor), Some(rx))
            }
        }
    } else {
        (None, None)
    };

    let mut current_loop = 0u32;
    let mut should_continue = true;
    // always do a full rule match on the first loop, or on config reload
    let mut full_process_level_match = true;
    // reduce api calls when continues_process_level_apply cli flag is not set
    let mut process_level_applied: List<[u32; PIDS]> = List::new();
    // avoid re-applying thread-level configs in a single iteration, which breaks scheduler's call based data tracking
    let mut thread_level_applied: List<[u32; PENDING]> = List::new();
    // both-level apply exists to reduce get_threads' enumeration and merge logs for a same process
    let mut process_level_pending: List<[u32; PENDING]> = List::new();
    let mut prime_core_scheduler = PrimeThreadScheduler::new(configs.constants.clone());
    // engine3 state exists for v2 runs too but stays empty; all
    // v3-vs-v2 dispatch below keys off runtime3, never off engine emptiness.
    let mut engine3_state = Engine::new(runtime3.as_ref().map(|rt| rt.hyst).unwrap_or_default());
    let mut job_manager = JobObjectManager::new();

    while should_continue {
        if cli.log_loop {
            log!("Loop {} started", current_loop + 1);
        }
        let buffer = &mut SNAPSHOT_BUFFER.lock().unwrap();
        let pid_to_process = &mut PID_TO_PROCESS_MAP.lock().unwrap();
        buffer.clear();
        pid_to_process.clear();
        match ProcessSnapshot::take(buffer, pid_to_process) {
            Err(err) => {
                log!("Failed to take process snapshot: {}", err);
            }
            Ok(processes) => {
                let pids_and_names: List<[(u32, &str); PIDS]> = processes.pid_to_process.values().map(|p| (p.pid(), p.get_name())).collect();
                // The ledger is pure derived state (rules x live pids x
                // topology), rebuilt every loop so a process exit frees its
                // cores with zero incremental bookkeeping (ledger.rs docs).
                let ledger = runtime3
                    .as_ref()
                    .map(|rt| engine3::build_ledger(&rt.rules, &rt.topo, &pids_and_names));
                prime_core_scheduler.reset_alive();
                engine3_state.reset_alive();
                for (grade, graded_process_level_configs) in &configs.process_level_configs {
                    // process_level_pending dont respect grade being applied just in time
                    // retain for less iterations
                    process_level_pending.retain(|pid_pending| {
                        !pids_and_names.iter().any(|(pid, name)| -> bool {
                            if pid == pid_pending {
                                if let Some(process_level_config) = graded_process_level_configs.get(*name)
                                    && let Some(process) = processes.pid_to_process.get(pid)
                                {
                                    apply_config(
                                        &cli,
                                        &configs,
                                        &mut prime_core_scheduler,
                                        &mut job_manager,
                                        &mut process_level_applied,
                                        &mut thread_level_applied,
                                        grade,
                                        pid,
                                        name,
                                        process_level_config,
                                        process,
                                        runtime3.as_ref(),
                                        ledger.as_ref(),
                                        &mut engine3_state,
                                    );
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        })
                    });
                    // fallback of cli flag -no_etw, and processes launched before this project's process's running
                    if !full_process_level_match
                        && (!current_loop.is_multiple_of(*grade)
                            || (prime_core_scheduler.pid_to_process_stats.is_empty()
                                && engine3_state.is_empty()
                                && event_trace_receiver.is_some()))
                    {
                        continue;
                    }
                    for (pid, name) in &pids_and_names {
                        let Some(process_level_config) = graded_process_level_configs.get(*name) else {
                            continue;
                        };
                        let Some(process) = processes.pid_to_process.get(pid) else {
                            continue;
                        };
                        if cli.continuous_process_level_apply || !process_level_applied.contains(pid) {
                            apply_config(
                                &cli,
                                &configs,
                                &mut prime_core_scheduler,
                                &mut job_manager,
                                &mut process_level_applied,
                                &mut thread_level_applied,
                                grade,
                                pid,
                                name,
                                process_level_config,
                                process,
                                runtime3.as_ref(),
                                ledger.as_ref(),
                                &mut engine3_state,
                            );
                        }
                    }
                }

                // the scheduler should be inited before thread-level config applying in its previous both-level apply
                if !prime_core_scheduler.pid_to_process_stats.is_empty() {
                    for (grade, graded_thread_level_configs) in &configs.thread_level_configs {
                        for (pid, name) in &pids_and_names {
                            // reset_alive() is called each iter, so non-grade loops should set alive status
                            if !current_loop.is_multiple_of(*grade) {
                                if prime_core_scheduler.pid_to_process_stats.get(pid).is_some() {
                                    prime_core_scheduler.set_alive(*pid);
                                }
                                continue;
                            }
                            if thread_level_applied.contains(pid) {
                                continue;
                            }
                            let Some(thread_level_config) = graded_thread_level_configs.get(*name) else {
                                continue;
                            };
                            let Some(process) = processes.pid_to_process.get(pid) else {
                                continue;
                            };
                            let mut result = ApplyConfigResult::new();
                            let threads_cache: OnceCell<HashMap<u32, SYSTEM_THREAD_INFORMATION>> = OnceCell::new();
                            let threads = || threads_cache.get_or_init(|| process.get_threads());
                            apply_thread_level(
                                *pid,
                                thread_level_config,
                                &mut prime_core_scheduler,
                                process,
                                &threads,
                                cli.dry_run,
                                &mut result,
                            );
                            log_apply_results(pid, &thread_level_config.name, result);
                        }
                    }
                }

                // engine3 counterpart of the thread-level loop above: the
                // both-level apply only runs for processes newly matched at
                // process level, so subsequent grade loops re-decide pools
                // here. Pids enter engine3_state through the both-level
                // apply, exactly like v2's scheduler state.
                if !engine3_state.is_empty()
                    && let (Some(rt), Some(lg)) = (runtime3.as_ref(), ledger.as_ref())
                {
                    for (pid, name) in &pids_and_names {
                        let Some(rule) = rt.rule_for(name) else {
                            continue;
                        };
                        // reset_alive() runs each iter, so non-grade loops
                        // must keep tracked pids alive (v2's guarded
                        // set_alive pattern, engine3's touch_alive).
                        if !current_loop.is_multiple_of(rule.every) {
                            engine3_state.touch_alive(*pid);
                            continue;
                        }
                        if thread_level_applied.contains(pid) || (rule.pools.is_empty() && rule.ideals.is_empty() && rule.track == 0) {
                            continue;
                        }
                        let Some(process) = processes.pid_to_process.get(pid) else {
                            continue;
                        };
                        let mut result = ApplyConfigResult::new();
                        let threads_map = process.get_threads();
                        engine3::apply_rule(*pid, name, rule, rt, lg, &mut engine3_state, &threads_map, cli.dry_run, &mut result);
                        log_apply_results(pid, &name.to_string(), result);
                    }
                }

                if event_trace_receiver.is_none() || !prime_core_scheduler.pid_to_process_stats.is_empty() || !engine3_state.is_empty() {
                    // fallback of cli flag -no_etw or threal_level tracking, resource cleanup and state update
                    let dead_pids: List<[u32; PENDING]> = prime_core_scheduler
                        .pid_to_process_stats
                        .iter()
                        .filter_map(|(pid, process_stats)| if !process_stats.alive { Some(*pid) } else { None })
                        .collect();
                    dead_pids.into_iter().for_each(|pid| {
                        prime_core_scheduler.drop_process_by_pid(&pid);
                    });
                    let dead_pids3: List<[u32; PENDING]> = engine3_state
                        .pids
                        .iter()
                        .filter_map(|(pid, state)| if !state.alive { Some(*pid) } else { None })
                        .collect();
                    dead_pids3.into_iter().for_each(|pid| {
                        engine3_state.drop_process_by_pid(pid);
                    });
                    purge_fail_map(&pids_and_names);
                    process_level_applied.retain(|pid| pids_and_names.iter().any(|(p, _)| p == pid));
                }
                if cli.dry_run {
                    should_continue = false;
                }
            }
        };
        process_find(&cli, &configs, &blacklist)?;

        let _ = get_logger_find!().flush();
        let _ = get_logger!().flush();
        current_loop += 1;
        if let Some(max_loops) = cli.loop_count
            && current_loop >= max_loops
        {
            if cli.log_loop {
                log!("Completed {} loops, exiting", max_loops);
            }
            should_continue = false;
        }
        process_level_pending.clear(); // SAFETY: avoid short-lived process not found in retain's pid grows
        full_process_level_match = false;
        if should_continue {
            let mut etw_sleep = false;
            if prime_core_scheduler.pid_to_process_stats.is_empty() // thread-level config needs to track threading performance
                && engine3_state.is_empty()
                && !cli.continuous_process_level_apply
                && let Some(ref event_trace_receiver) = event_trace_receiver
            {
                etw_sleep = true;
                loop {
                    match event_trace_receiver.recv_timeout(Duration::from_millis(((cli.interval_ms + 16) / 2) as u64)) {
                        Err(RecvTimeoutError::Disconnected) => {
                            should_continue = false;
                            break; // probably another ProcGovernor instance is running and reusing the same event trace pipe
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            if !process_level_pending.is_empty() {
                                break;
                            }
                        }
                        Ok(event) => {
                            let empty_pending_pre = process_level_pending.is_empty();
                            if event.is_start {
                                process_level_pending.push(event.pid);
                            } else {
                                process_level_pending.retain(|&mut pid| pid != event.pid);
                                process_level_applied.retain(|&mut pid| pid != event.pid);
                                get_pid_map_fail_entry_set!().remove(&event.pid);
                                prime_core_scheduler.drop_process_by_pid(&event.pid);
                            }
                            if (!empty_pending_pre
                                && Local::now() - *get_local_time!() > TimeDelta::milliseconds(((cli.interval_ms - 16) / 2) as i64))
                                || (empty_pending_pre
                                    && !process_level_pending.is_empty()
                                    && Local::now() - *get_local_time!() > TimeDelta::milliseconds(cli.interval_ms as i64))
                            {
                                break;
                            }
                        }
                    }
                }
            }
            if !etw_sleep {
                thread::sleep(Duration::from_millis(cli.interval_ms as u64));
            }

            *get_local_time!() = Local::now();
            process_level_applied.dedup();
            thread_level_applied.clear();
            process_level_pending.dedup();
            hotreload_blacklist(&cli, &mut blacklist, &mut last_blacklist_mod_time);
            if runtime3.is_some() {
                // v3 files reload through engine3 (full engine state reset);
                // the v2 hotreload path must not run for them.
                engine3::hotreload(
                    &cli,
                    &mut configs,
                    &mut runtime3,
                    &mut engine3_state,
                    &mut last_config_mod_time,
                    &mut process_level_applied,
                    &mut full_process_level_match,
                );
            } else {
                hotreload_config(
                    &cli,
                    &mut configs,
                    &mut last_config_mod_time,
                    &mut prime_core_scheduler,
                    &mut process_level_applied,
                    &mut full_process_level_match,
                );
            }
        }
    }
    // Bounded -loop runs usually end before any tracked pid exits, so this
    // sweep is the only place their track=N report can be observed (v2 only
    // reports on process death). A no-op for v2 runs (empty engine).
    engine3_state.shutdown_reports();
    if let Some(mut event_trace_monitor) = event_trace_monitor {
        event_trace_monitor.stop();
        log!("ETW process monitor stopped");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[allow(unused)]
    use proc_governor::{
        collections::HashMap,
        process::ProcessSnapshot,
        winapi::{
            enable_debug_privilege, enable_inc_base_priority_privilege, get_thread_handle, get_thread_start_address,
            resolve_address_to_module, win_unicode_string_to_string,
        },
    };
    use std::{process, thread};

    #[test]
    #[ignore]
    fn test_system_process_information() {
        let mut buffer = Vec::new();
        let mut pid_to_process = HashMap::default();
        let _ = ProcessSnapshot::take(&mut buffer, &mut pid_to_process);
        let _p = pid_to_process.get(&process::id()).unwrap().process;
        let _r = r##"
            p.BasePriority = 8
            p.CreateTime.QuadPart() = 134326939889799226
            p.CycleTime = 20020032396
            p.HandleCount = 443
            p.HardFaultCount = 79
            p.image_name = "sing-box.exe"   // win_unicode_string_to_string
            p.InheritedFromUniqueProcessId = 0x00000000000016f4
            p.KernelTime.QuadPart() = 24687500
            p.NextEntryOffset = 2176
            p.NumberOfThreads = 19
            p.NumberOfThreadsHighWatermark = 21
            p.OtherOperationCount.QuadPart() = 81616
            p.OtherTransferCount.QuadPart() = 76877358
            p.PageFaultCount = 48545
            p.PagefileUsage = 62930944
            p.PeakPagefileUsage = 65732608
            p.PeakVirtualSize = 5699604480
            p.PeakWorkingSetSize = 36585472
            p.PrivatePageCount = 62930944
            p.QuotaNonPagedPoolUsage = 33272
            p.QuotaPagedPoolUsage = 317616
            p.QuotaPeakNonPagedPoolUsage = 2773060
            p.QuotaPeakPagedPoolUsage = 339696
            p.ReadOperationCount.QuadPart() = 6
            p.ReadTransferCount.QuadPart() = 10332
            p.SessionId = 1
            p.UniqueProcessId = 0x00000000000037f0
            p.UniqueProcessKey = 0
            p.UserTime.QuadPart() = 35312500
            p.VirtualSize = 5699604480
            p.WorkingSetPrivateSize.QuadPart() = 10772480
            p.WorkingSetSize = 19431424
            p.WriteOperationCount.QuadPart() = 2652
            p.WriteTransferCount.QuadPart() = 319423
        "##;
    }

    #[test]
    #[ignore]
    fn test_system_thread_information() {
        // administrator privilege
        enable_debug_privilege(false);
        enable_inc_base_priority_privilege(false);
        // ^^^ 3 legal ways to expand access
        let mut buffer = Vec::new();
        let mut pid_to_process = HashMap::default();
        for _i in [0..100] {
            thread::sleep(std::time::Duration::from_millis(10));
        }
        let _ = ProcessSnapshot::take(&mut buffer, &mut pid_to_process);
        let _p = pid_to_process.get(&process::id()).unwrap();
        let _ts = _p.get_threads();
        let _t = _ts.values().into_iter().next().unwrap();
        let _th = get_thread_handle(_t.ClientId.UniqueThread as u32, _t.ClientId.UniqueProcess as u32, ".").unwrap();
        let _r = r##"
            t.BasePriority = 8
            t.ClientId.UniqueProcess = 0x00000000000012a4
            t.ClientId.UniqueThread = 0x0000000000002fac
            t.ContextSwitches = 11
            t.CreateTime.QuadPart() = 134327212369715938
            t.KernelTime.QuadPart() = 0 // Windows cant update this counter before the test completes, hardcode pid to an existing process would print valid value like 2031025
            t.Priority = 9
            resolve_address_to_module(process::id() as u32, get_thread_start_address(_th.r_handle)) = "proc_governor-0c0c2daa19956e1c.exe+0xA1950"  // r_limited_handle fails with 0
            t.ThreadState = 2
            t.UserTime.QuadPart() = 0   // same reason as above
            t.WaitReason = 0
            t.WaitTime = 1745000
            "##;
    }
}
