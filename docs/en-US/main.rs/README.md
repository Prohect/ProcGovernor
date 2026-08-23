# main module (ProcGovernor)

The `main` module is the application entry point and top-level orchestrator of ProcGovernor. It parses CLI arguments, dispatches between several one-shot operational modes (help, convert, migrate, autogroup, topology, validate, process-logs) and - for the default service mode - runs the main polling loop that takes process snapshots, matches them against configuration rules, and delegates to the [apply](../apply.rs/README.md) module for enforcement. It also integrates the v3 engine: for a v3 config file it builds a [Runtime3](../engine3/mod.rs/Runtime3.md)/[Loaded3](../engine3/mod.rs/Loaded3.md), holds an [Engine](../engine3/stats.rs/Engine.md) and a per-loop [CoreLedger](../engine3/ledger.rs/CoreLedger.md), dispatches thread-level work through [engine3::apply_rule](../engine3/mod.rs/apply_rule.md), and can fall back to the v2 [apply_config](apply_config.md) path for v2 config files. It manages ETW-based reactive sleep, hot-reloading of the config and blacklist files, and a find-mode that discovers unmanaged processes.

## Functions

| Name | Description |
|------|-------------|
| [apply_process_level](apply_process_level.md) | Applies job object affinity (kernel-enforced) and then all remaining process-level settings (priority, affinity, CPU set, IO priority, memory priority) for one process. |
| [apply_thread_level](apply_thread_level.md) | Applies all v2 thread-level settings (prime thread scheduling, ideal processor assignment, cycle time tracking). The v3 counterpart is dispatched to engine3 pools instead. |
| [apply_config](apply_config.md) | Combined entry point that applies both process-level and thread-level configs for a matched process, dispatching thread-level work to either the v2 scheduler or the v3 engine depending on the config format. |
| [log_apply_results](log_apply_results.md) | Formats and logs an [ApplyConfigResult](../apply.rs/ApplyConfigResult.md) with aligned multi-line output. |
| [process_logs](process_logs.md) | Post-processes find-mode log files to discover new unmanaged processes and locate their executables. |
| [process_find](process_find.md) | Takes a process snapshot and logs any process with default (full) CPU affinity not in config or blacklist. |
| [main](main.md) | Application entry point. Handles CLI dispatch, the v2 vs v3 load path, privilege elevation, ETW monitor, the main loop, and graceful shutdown. |

## See Also

| Topic | Link |
|-------|------|
| Apply engine | [apply.rs](../apply.rs/README.md) |
| CLI argument parsing | [CliArgs](../cli.rs/CliArgs.md) |
| Configuration types | [ConfigResult](../config.rs/ConfigResult.md), [ProcessLevelConfig](../config.rs/ProcessLevelConfig.md), [ThreadLevelConfig](../config.rs/ThreadLevelConfig.md) |
| v3 config parser | [config3](../config3/mod.rs/README.md) |
| v3 pool engine | [engine3](../engine3/mod.rs/README.md) |
| v3 engine state | [Engine](../engine3/stats.rs/Engine.md) |
| v3 core ledger | [CoreLedger](../engine3/ledger.rs/CoreLedger.md) |
| Prime thread scheduler | [PrimeThreadScheduler](../scheduler.rs/PrimeThreadScheduler.md) |
| Process snapshot | [ProcessSnapshot](../process.rs/ProcessSnapshot.md), [ProcessEntry](../process.rs/ProcessEntry.md) |
| ETW monitor | [EtwProcessMonitor](../event_trace.rs/EtwProcessMonitor.md) |
| CPU topology | [topology](../topology.rs/README.md) |
| Priority enums | [ProcessPriority](../priority.rs/ProcessPriority.md), [IOPriority](../priority.rs/IOPriority.md), [MemoryPriority](../priority.rs/MemoryPriority.md), [ThreadPriority](../priority.rs/ThreadPriority.md) |
| Win32 helpers | [winapi.rs](../winapi.rs/README.md) |
| Logging | [logging.rs](../logging.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
