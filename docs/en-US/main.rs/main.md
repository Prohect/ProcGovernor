# main function (main.rs)

Application entry point for ProcGovernor. Parses command-line arguments, dispatches to the appropriate operational mode, and - for the default service mode - runs the main polling loop that enforces process and thread configuration on running Windows processes. The same loop serves both v2 and v3 config files, branching on the detected config format at end-to-end points (load, thread dispatch, and hot-reload).

## Syntax

```rust
fn main() -> windows::core::Result<()>
```

## Return value

`windows::core::Result<()>` - Returns `Ok(())` on graceful shutdown. Propagates Windows errors from snapshot creation or CLI parsing. A failed v3 load also returns `Ok(())` because the load already printed its parse report.

## Remarks

The function implements a multi-phase startup followed by a continuous enforcement loop.

### Phase 1 - CLI dispatch

1. **Parse arguments** - Calls [`parse_args`](../cli.rs/parse_args.md) to populate a [`CliArgs`](../cli.rs/CliArgs.md) struct.
2. **Mode dispatch** - Checks for early-exit modes in order:
   - `-help` -> [`print_help`](../cli.rs/print_help.md) and return.
   - `-helpall` -> [`print_help_all`](../cli.rs/print_help_all.md) and return.
   - `-convert` -> [`convert`](../config.rs/convert.md) and return.
   - `-migrate` -> [`config3::migrate`](../config3/migrate.rs/migrate.md) and return - a v2-to-v3 file translation that leaves the v2 runtime untouched (DESIGN_V3.md step 3).
   - `-autogroup` -> [`sort_and_group_config`](../config.rs/sort_and_group_config.md) and return.
   - `-topology` -> [`topology::print_report`](../topology.rs/print_report.md) and return. This is a pure info tool that runs **before** config load, elevation, and privilege acquisition because it only needs the detected machine topology.
   - `-validate` **and** the config is a v3 file -> [`config3::validate_file`](../config3/mod.rs/validate_file.md) and return. v3 validation is reported from the parser alone; for a v2 file, validation is handled later in the v2 load path.

### Phase 2 - Configuration and privilege setup

3. **v2/v3 load path** - The config format is chosen by [`config3::is_v3_file`](../config3/mod.rs/is_v3_file.md):
   - **v3 file** - Calls [`engine3::load`](../engine3/mod.rs/load.md), which parses, prints the parse report, and translates process-level fields into a legacy [`ConfigResult`](../config.rs/ConfigResult.md). The resulting [Runtime3](../engine3/mod.rs/Runtime3.md) is stored in `runtime3`. Thread-level work is *not* placed in `configs.thread_level_configs`; it is dispatched to engine3 pools in the loop. A load failure returns `Ok(())` because the report already showed the errors (and `validate_mode` for v3 returned even earlier).
   - **v2 file** - Calls [`read_config`](../config.rs/read_config.md), prints the report, and returns early if the config has errors **or** `validate_mode` is set.
4. **Read blacklist** - Optionally reads a blacklist file of process names to ignore.
5. **Empty check** - If both config and blacklist are empty and find mode is not enabled, exits.
6. **Enable privileges** - Calls [`enable_debug_privilege`](../winapi.rs/enable_debug_privilege.md) and [`enable_inc_base_priority_privilege`](../winapi.rs/enable_inc_base_priority_privilege.md) for the current process token.
7. **Timer resolution** - Calls [`set_timer_resolution`](../winapi.rs/set_timer_resolution.md) to set the system timer to the configured resolution.
8. **UAC elevation** - If not running as administrator and `-noUAC` is not set, calls [`request_uac_elevation`](../winapi.rs/request_uac_elevation.md) to re-launch the process elevated.
9. **Terminate children** - Calls [`terminate_child_processes`](../winapi.rs/terminate_child_processes.md) to clean up prior non-elevated instances.

### Phase 3 - ETW monitor

10. **Start ETW** - Unless `-no_etw` is set, starts an [`EtwProcessMonitor`](../event_trace.rs/EtwProcessMonitor.md) that delivers process start/stop events over an `mpsc` channel. If ETW fails, falls back to polling-only mode.

### Phase 4 - Main loop

The loop repeats until shutdown (dry-run completes after one iteration, `-loop` caps iterations, or ETW channel disconnects):

11. **Take snapshot** - Clears the shared [`SNAPSHOT_BUFFER`](../process.rs/ProcessSnapshot.md) and [`PID_TO_PROCESS_MAP`](../process.rs/ProcessEntry.md), then calls [`ProcessSnapshot::take`](../process.rs/ProcessSnapshot.md) to enumerate all running processes. The `pids_and_names` list is collected once and reused across all passes.
12. **Build v3 ledger** - For a v3 run, [`engine3::build_ledger`](../engine3/mod.rs/build_ledger.md) reconstructs the global physical-core claim map (rules x live pids x topology) every loop, so a process exit frees its cores with zero incremental bookkeeping.
13. **Reset liveness** - Calls `reset_alive()` on both the v2 `prime_core_scheduler` and the v3 `engine3_state` so dead pids are discovered in the cleanup pass.
14. **Match rules** - Iterates graded config rules. For each grade and process name match, calls [`apply_config`](apply_config.md) which handles process-level application plus thread-level dispatch (v2 scheduler or v3 engine).
    - **ETW pending list** - Processes received from ETW events are applied eagerly via `process_level_pending`, which is drained by matching against snapshot data in the retain loop.
    - **Full match vs. graded** - The first loop iteration (and after config reload) does a full match against all processes. Subsequent iterations only match processes at their configured grade interval. The grade fallback also considers `engine3_state.is_empty()` so an engine3 run stays live the same way a v2 scheduler run does.
    - **Continuous apply** - When `-continuous_process_level_apply` is set, process-level configs are reapplied every iteration. Otherwise, `process_level_applied` tracks PIDs that have already been configured.
15. **v2 thread-level pass** - For v2 runs, after the combined pass, runs a dedicated thread-level-only pass for processes already initialized by the [PrimeThreadScheduler](../scheduler.rs/PrimeThreadScheduler.md), applying cycle-time-based scheduling at each grade interval. Non-grade loops call `set_alive` on tracked pids so they are not collected as dead.
16. **v3 engine3 thread-level pass** - The engine3 counterpart of the step above. For each live pid matching a v3 rule, it either re-decides pools via [engine3::apply_rule](../engine3/mod.rs/apply_rule.md) at the rule's `every` interval, or calls `touch_alive` on non-grade loops to keep the pid from being treated as dead. Pids enter `engine3_state` through the both-level apply.
17. **Cleanup** - Removes dead PIDs from `prime_core_scheduler` and `engine3_state`, prunes the fail map, and retains only live pids in `process_level_applied`.
18. **Find mode** - Calls [`process_find`](process_find.md) to log unmanaged processes.
19. **Flush logs** - Flushes both the main logger and find logger.

### Phase 5 - Sleep and hot-reload

20. **ETW-reactive sleep** - When neither the v2 scheduler nor `engine3_state` has tracking state, the loop blocks on the ETW channel with a timeout of `(interval_ms + 16) / 2` milliseconds. Process start events are queued into `process_level_pending`; stop events remove PIDs from tracking. The loop breaks when pending items have accumulated long enough (approximately `interval_ms`).
21. **Polling sleep** - When ETW sleep is not applicable (thread-level tracking active, ETW disabled, or `-continuous_process_level_apply`), falls back to a simple `thread::sleep` for `interval_ms`.
22. **Hot-reload** - Always calls [`hotreload_blacklist`](../config.rs/hotreload_blacklist.md). For the config file it branches on format: a v3 run calls [engine3::hotreload](../engine3/mod.rs/hotreload.md) (full engine state reset, configs/runtime3/engine3 all swapped), while a v2 run calls [`hotreload_config`](../config.rs/hotreload_config.md). On config reload, resets `process_level_applied` and triggers a full match on the next iteration.

### Phase 6 - Shutdown

23. **Engine3 shutdown reports** - Calls `engine3_state.shutdown_reports()` so that bounded `-loop` runs can still observe a `track=N` report (v2 only reports on process death).
24. **Stop ETW** - Calls `EtwProcessMonitor::stop()` to tear down the ETW trace session.

### Key state variables

| Variable | Type | Purpose |
|----------|------|---------|
| `runtime3` | `Option<Runtime3>` | The v3 runtime (rules, hysteresis, topology). `None` for a v2 config; presence drives all v2-vs-v3 dispatch. |
| `engine3_state` | `Engine` | v3 per-(pid, tid) runtime state. Exists for v2 runs too but stays empty. |
| `job_manager` | `JobObjectManager` | Manages named Windows Job Objects for kernel-enforced affinity. |
| `process_level_applied` | `SmallVec<[u32; PIDS]>` | PIDs that have already received process-level config. Prevents redundant re-application. |
| `thread_level_applied` | `SmallVec<[u32; PENDING]>` | PIDs that received thread-level config in the current iteration. Cleared each loop. |
| `process_level_pending` | `SmallVec<[u32; PENDING]>` | PIDs received from ETW process start events awaiting application. |
| `full_process_level_match` | `bool` | When `true`, all processes are matched regardless of grade. Set on first loop and config reload. |
| `current_loop` | `u32` | Monotonically increasing loop counter. Used with grade-based modulo scheduling. |

### ETW sleep algorithm

The ETW-reactive sleep avoids fixed-interval polling when only process-level configs are active. Instead of sleeping for `interval_ms`, the loop waits on the ETW channel:

- On **timeout** with an empty pending list, continues waiting.
- On **timeout** with a non-empty pending list, breaks to process pending items.
- On **process start event**, adds the PID to pending; breaks when enough wall-clock time has elapsed.
- On **process stop event**, removes the PID from all tracking structures.
- On **channel disconnect**, sets `should_continue = false` (another instance may have taken over the ETW session).

This results in lower CPU usage during idle periods while maintaining fast reaction to new process launches.

### v2 vs v3 end-to-end branching

The dual-engine design is realized by branching on `runtime3` at three points rather than forking the whole loop:

- **Load** - v3 files go through `engine3::load` (which emits the translated ConfigResult); v2 files go through `read_config`.
- **Thread dispatch** - `apply_config` routes thread-level work to v2 `apply_thread_level` for v2 files and to `engine3::apply_rule` for v3 files; the loop's dedicated thread-level passes mirror this split.
- **Hot-reload** - v3 files reload through `engine3::hotreload`; v2 files through `hotreload_config`.

The old v2 `hotreload_config` and v2 `process-level` machinery are reused verbatim for the translated v3 process-level fields, so the only new code is the engine3 wiring around them.

## Requirements

| | |
|---|---|
| **Module** | `src/main.rs` |
| **Callers** | Rust runtime (`fn main`) |
| **Callees** | [`parse_args`](../cli.rs/parse_args.md), [`read_config`](../config.rs/read_config.md), [`engine3::load`](../engine3/mod.rs/load.md), [`engine3::build_ledger`](../engine3/mod.rs/build_ledger.md), [`engine3::apply_rule`](../engine3/mod.rs/apply_rule.md), [`engine3::hotreload`](../engine3/mod.rs/hotreload.md), [`config3::is_v3_file`](../config3/mod.rs/is_v3_file.md), [`config3::validate_file`](../config3/mod.rs/validate_file.md), [`config3::migrate`](../config3/migrate.rs/migrate.md), [`topology::print_report`](../topology.rs/print_report.md), [`apply_config`](apply_config.md), [`apply_thread_level`](apply_thread_level.md), [`process_find`](process_find.md), [`process_logs`](process_logs.md), [`log_apply_results`](log_apply_results.md), [`EtwProcessMonitor::start`](../event_trace.rs/EtwProcessMonitor.md), [`ProcessSnapshot::take`](../process.rs/ProcessSnapshot.md), [`hotreload_config`](../config.rs/hotreload_config.md), [`hotreload_blacklist`](../config.rs/hotreload_blacklist.md), [`enable_debug_privilege`](../winapi.rs/enable_debug_privilege.md), [`request_uac_elevation`](../winapi.rs/request_uac_elevation.md), [`set_timer_resolution`](../winapi.rs/set_timer_resolution.md), [`terminate_child_processes`](../winapi.rs/terminate_child_processes.md) |
| **Win32 API** | [`CreateToolhelp32Snapshot`](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-createtoolhelp32snapshot) (via `ProcessSnapshot`), ETW via [`EVENT_TRACE_PROPERTIES`](https://learn.microsoft.com/en-us/windows/win32/api/evntrace/) |
| **Privileges** | `SeDebugPrivilege`, `SeIncreaseBasePriorityPrivilege`, Administrator (via UAC) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [main.rs](README.md) |
| CLI arguments | [CliArgs](../cli.rs/CliArgs.md) |
| Configuration result | [ConfigResult](../config.rs/ConfigResult.md) |
| v3 engine | [engine3](../engine3/mod.rs/README.md) |
| v3 engine state | [Engine](../engine3/stats.rs/Engine.md) |
| Apply engine | [apply.rs](../apply.rs/README.md) |
| Prime thread scheduler | [PrimeThreadScheduler](../scheduler.rs/PrimeThreadScheduler.md) |
| ETW process monitor | [EtwProcessMonitor](../event_trace.rs/EtwProcessMonitor.md) |
| CPU topology printer | [topology::print_report](../topology.rs/print_report.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
