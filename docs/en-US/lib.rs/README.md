# lib module (ProcGovernor)

`lib.rs` is the crate root of the `proc_governor` library. It declares every public module of the crate; it contains no logic itself. A single line per module controls what is compiled and exported. The crate is structured as a library so the service binary (`main.rs`) and the diagnostic worker binary (`pg_worker.rs`) can share the governor, apply, configuration, and Win32 logic rather than duplicating it.

## Modules

| Module | Source | Description |
|--------|--------|-------------|
| [apply](../apply.rs/README.md) | `src/apply.rs` | Applies process-level and thread-level settings to matched processes (priority, affinity, CPU set, IO/memory priority, ideal processors, prime-thread scheduling). |
| [cli](../cli.rs/README.md) | `src/cli.rs` | Command-line argument parsing for the main binary, including help and the `CliArgs` struct. |
| [collections](../collections.rs/README.md) | `src/collections.rs` | Internal collection types (`HashMap`, `List`, `CONSUMER_CPUS`) and allocation helpers. |
| [config](../config.rs/README.md) | `src/config.rs` | v2 INI-format configuration parsing, rule resolution, and the `ConfigResult` / `ProcessLevelConfig` / `ThreadLevelConfig` types. |
| [config3](../config3/mod.rs/README.md) | `src/config3/` | v3 strict config parser (`DESIGN_V3.md` section 2): unknown key or alias is a hard error, and it feeds the v3 pool engine. |
| [engine3](../engine3/) | `src/engine3/` | v3 pool engine (`DESIGN_V3.md` step 4): selection, two-tier placement, ledger, stats, and actuation split into decide/do modules. |
| [error_codes](../error_codes.rs/README.md) | `src/error_codes.rs` | Maps Win32 and NTSTATUS codes to human-readable messages for logging. |
| [event_trace](../event_trace.rs/README.md) | `src/event_trace.rs` | ETW-based process start/stop monitoring (`EtwProcessMonitor`) for reactive wake-up. |
| [job_object](../job_object.rs/README.md) | `src/job_object.rs` | Kernel-enforced job-object affinity via `JobObjectManager`. |
| [logging](../logging.rs/README.md) | `src/logging.rs` | Log message formatting, fail-map bookkeeping, and `Operation` categories. |
| [priority](../priority.rs/README.md) | `src/priority.rs` | Process/thread/I/O/memory priority enums and helpers. |
| [process](../process.rs/README.md) | `src/process.rs` | Process enumeration snapshots (`ProcessSnapshot`, `ProcessEntry`). |
| [scheduler](../scheduler.rs/README.md) | `src/scheduler.rs` | Prime-thread scheduler (`PrimeThreadScheduler`) and per-thread runtime stats. |
| [topology](../topology.rs/) | `src/topology.rs` | Machine topology detection backing the v3 cpu-spec built-ins (`pcores` / `ecores` / `all`) and the `-topology` mode. |
| [winapi](../winapi.rs/README.md) | `src/winapi.rs` | Win32/ntdll wrappers: privilege elevation, CPU-set conversions, thread/process handles, timer resolution, ideal processors. |

## Binaries

| Binary | Doc | Description |
|--------|-----|-------------|
| [main](../main.rs/README.md) | `src/main.rs` | Service entry point: CLI dispatch, config, privilege/UAC, ETW monitor, main polling loop. |
| pg_worker ([README](../bin/pg_worker.rs/README.md)) | `src/bin/pg_worker.rs` | Diagnostic worker binary that generates CPU load and self-reports the scheduler state a governor applied to it. |

## Why a crate root with no logic

All behavior lives in the module files; `lib.rs` only re-exports them. Centralizing the module list here means the library exposes a single, reviewable surface of public modules, and both binaries link it as a dependency. This is what lets the diagnostic worker share the exact CPU-set-index and priority logic of the service - the reason its self-reports are comparable to the governor's own log lines.

## See Also

| Topic | Link |
|-------|------|
| v3 engine design | [DESIGN_V3.md](../../../DESIGN_V3.md) |
| Diagnostic worker | [pg_worker module](../bin/pg_worker.rs/README.md) |
| Main service entry point | [main module](../main.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
