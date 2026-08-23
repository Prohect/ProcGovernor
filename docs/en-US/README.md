# ProcGovernor Documentation (en-US)

ProcGovernor is a Windows service written in Rust that manages process CPU affinity, priority, IO priority, memory priority, and thread scheduling via a line-oriented configuration file. It supports hot-reloading of configuration, ETW-based reactive process detection, physical-core thread pools with hysteresis (v3), and tools for Process Lasso config conversion.

> **v3 note**: both engines are documented. A v3 config (`@version = 3`, see [config3/mod.rs](config3/mod.rs/README.md)) is parsed and enforced by the `engine3` thread-pool engine; a legacy v2 config is parsed by [config.rs](config.rs/README.md) and enforced by the v2 pipeline in [apply.rs](apply.rs/README.md) and [scheduler.rs](scheduler.rs/README.md). Hybrid P/E-core topology detection ([topology.rs](topology.rs/README.md)) makes v3 configs portable across CPUs and HyperThreading on/off states. The authoritative design rationale is [DESIGN_V3.md](../../DESIGN_V3.md) in the repo root.

## Modules

| Module | Description |
|--------|-------------|
| [lib.rs](lib.rs/README.md) | Crate root - declares all public modules and binaries |
| [main.rs](main.rs/README.md) | Application entry point and main loop orchestrator (routes v2/v3) |
| [cli.rs](cli.rs/README.md) | Command-line argument parsing, modes, and help output |
| [config.rs](config.rs/README.md) | v2 configuration file parsing, validation, hot-reload |
| [config3/mod.rs](config3/mod.rs/README.md) | v3 config DSL parser (directives, aliases, rules, groups, pools) |
| [config3/cpu_expr.rs](config3/cpu_expr.rs/README.md) | v3 CPU-set expressions with topology built-ins (`pcores`/`ecores`/`all`) |
| [config3/migrate.rs](config3/migrate.rs/README.md) | v2 -> v3 config migration |
| [topology.rs](topology.rs/README.md) | Hybrid P/E-core physical topology detection |
| [engine3/mod.rs](engine3/mod.rs/README.md) | v3 engine - loads rules and applies them per process |
| [engine3/select.rs](engine3/select.rs/README.md) | v3 pool placement - hysteresis selection, tier-1 debounce, deal ring |
| [engine3/stats.rs](engine3/stats.rs/README.md) | v3 per-thread cycle accounting and live-state tracking |
| [engine3/actuate.rs](engine3/actuate.rs/README.md) | v3 actuation - pins/boosts/demotes threads via CPU sets |
| [engine3/ideal.rs](engine3/ideal.rs/README.md) | v3 ideal-processor hints (group-aware) |
| [engine3/ledger.rs](engine3/ledger.rs/README.md) | v3 cross-pool physical-core claims registry |
| [scheduler.rs](scheduler.rs/README.md) | v2 prime thread scheduler with hysteresis-based selection |
| [apply.rs](apply.rs/README.md) | v2 enforcement engine - applies all settings to processes |
| [job_object.rs](job_object.rs/README.md) | Kernel-enforced CPU affinity via Windows Job Objects |
| [process.rs](process.rs/README.md) | Process snapshot via NtQuerySystemInformation |
| [winapi.rs](winapi.rs/README.md) | Windows API wrappers (handles, CPU sets, privileges) |
| [event_trace.rs](event_trace.rs/README.md) | ETW consumer for real-time process start/stop monitoring |
| [logging.rs](logging.rs/README.md) | Logging infrastructure with file rotation and error dedup |
| [priority.rs](priority.rs/README.md) | Type-safe enums for Windows priority levels |
| [collections.rs](collections.rs/README.md) | Performance-oriented collection type aliases and constants |
| [error_codes.rs](error_codes.rs/README.md) | Human-readable Win32/NTSTATUS error lookup |
| [bin/pg_worker.rs](bin/pg_worker.rs/README.md) | Diagnostic worker binary that busily occupies CPU sets |

## Architecture Overview

The service is a loop-based enforcement program. v3 is the preferred path for new configs; v2 remains for legacy configs, unchanged.

1. **Config selection** - `main.rs` detects whether the config file is v2 or v3 (via `config3::is_v3_file`/`is_v3_content`). v2 goes through `config.rs`; v3 goes through `config3::parse`.
2. **Topology detection** - `topology.rs` enumerates CPU-set/group data and classifies physical cores as P (performance) or E (efficiency), enabling portable CPU expressions.
3. **Engine load** - v3: `engine3::load` translates the parsed `config3::Config` into `Rule3`s and a `Loaded3`, and `engine3::build_ledger` constructs the cross-pool core ledger. v2: `config.rs` produces process-level and thread-level rules.
4. **Main loop** - `main.rs` orchestrates the polling cycle, coordinates subsystems, handles hot-reload, and routes each process to either the v3 engine (`engine3::apply_rule`) or the v2 pipeline.
5. **Process snapshot** - `process.rs` takes a system-wide process snapshot via `NtQuerySystemInformation`.
6. **Apply enforcement** - v3 applies physical-core pools with hysteresis and tier-1 debounce (`engine3::select` -> `engine3::actuate`) plus ideal-processor hints (`engine3::ideal`); v2 applies job object affinity, CPU affinity, CPU sets, priority, IO priority, memory priority, and thread scheduling (`apply.rs`).
7. **Sleep / ETW wait** - the loop sleeps or waits for ETW process-start events from `event_trace.rs` before repeating.

Configuration hot-reload is supported: the service detects config file changes and re-parses without restart. The v3 pool scheduler in `engine3/select.rs` (like the v2 scheduler in `scheduler.rs`) uses hysteresis to avoid excessive thread migration between cores.

## Locales

| Locale | Link |
|--------|------|
| en-US | (this page) |
| zh-CN | [zh-CN](../zh-CN/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
