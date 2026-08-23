# stats module (ProcGovernor)

The `stats` module is the stateful edge of engine3. It holds the per-(pid, tid) runtime bookkeeping -- thread handles, cycle counters, hysteresis streaks, current placements, ideal assignments -- plus the cycle prefetch that feeds the decision core and the `track=N` exit report. All *decisions* live in `select.rs`; `stats.rs` is where `apply_rule` reads and writes the state those decisions need. It is deliberately separate so the decision path stays pure and testable, while the OS-facing state (handles, Win32 queries) is contained here.

The module owns the measurement lifecycle: `prefetch_cycles` opens handles and caches cycle/time counters, `measured_deltas` turns the cache into per-thread deltas for the selector, `commit_stats` promotes the cache to the "last" measurements the next delta is measured against, and `drop_process_by_pid`/`shutdown_reports` tear down a process (including the `track=N` exit report).

## Structs

| Name | Description |
|------|-------------|
| [Engine](Engine.md) | Top-level engine state: the per-pid map plus the global hysteresis defaults. Re-exported as `engine3::Engine`. |
| [PidState](PidState.md) | Per-process state: liveness, tracking config, threads, current placements, hysteresis streaks, ideal assignments, starvation log dedup. |
| [Placed](Placed.md) | A placement successfully applied to the OS: pool index, tier, applied cpu-set ids, and the priority last set. |
| [TidState](TidState.md) | Per-thread state: handle, cycle/time counters, original priority, and the snapshot row kept for the track report. |

## Functions

| Name | Description |
|------|-------------|
| [prefetch_cycles](prefetch_cycles.md) | Prefetches cycle counters for the threads worth measuring and cleans up dead threads. |
| [commit_stats](commit_stats.md) | Promotes the loop's cached measurements into the `last_*` fields the next delta is measured against. |
| [measured_deltas](measured_deltas.md) | Derives per-thread cycle deltas from the cache. |
| [module_of](module_of.md) | Resolves a thread's start address to a lowercased module string for logging and filters. |
| [log_open_failure](log_open_failure.md) | Logs a thread-handle open failure once per (pid, tid, name). |
| [log_win_error](log_win_error.md) | Logs a Win32 error for a thread operation once per (pid, tid, name). |
| [op_name](op_name.md) | Maps an `Operation` to its log-line string (module-private). |
| [live_tids](live_tids.md) | Returns the set of live tids from a thread snapshot. |

## Methods

| Name | Description |
|------|-------------|
| [Engine::new](Engine_new.md) | Creates a new engine with an empty pid map and the given global hysteresis defaults. |
| [Engine::is_empty](Engine_is_empty.md) | Returns `true` when the pid map is empty. |
| [Engine::reset_alive](Engine_reset_alive.md) | Marks every tracked pid dead (`alive = false`) at the start of a loop. |
| [Engine::set_alive](Engine_set_alive.md) | Marks a pid alive, creating its state on first sight. |
| [Engine::touch_alive](Engine_touch_alive.md) | Marks an existing pid alive without creating state. |
| [Engine::set_tracking](Engine_set_tracking.md) | Records the `track`/`name` for a pid's exit report. |
| [Engine::drop_process_by_pid](Engine_drop_process_by_pid.md) | Removes a process, closes its handles, and prints its track report. |
| [Engine::shutdown_reports](Engine_shutdown_reports.md) | Emits the track reports for all remaining pids at end of run. |

## See Also

| Topic | Link |
|-------|------|
| Engine module | [engine3](../mod.rs/README.md) |
| Decision consumer | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| Pure decision core | [select.rs](../select.rs/README.md) |
| Windows execution | [actuate.rs](../actuate.rs/README.md) |
| v2 scheduler equivalent | [PrimeThreadScheduler](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
