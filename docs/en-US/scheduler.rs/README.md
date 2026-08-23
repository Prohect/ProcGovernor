# scheduler module (ProcGovernor)

The `scheduler` module implements the v2 prime-thread scheduling engine: the legacy algorithm that identifies the hottest threads in a process and tracks their activity over time for CPU pinning decisions. It uses hysteresis-based selection to prevent promotion/demotion thrashing, where threads must sustain activity above an entry threshold for a minimum streak before being promoted, and must drop below a separate (lower) keep threshold before being demoted.

This module is the v2 prime-thread scheduler, kept for backward compatibility and for the v2-style `track=N` exit report. The forward-looking implementation is the new v3 `engine3` module ([mod](../engine3/mod.rs/README.md), [select](../engine3/select.rs/README.md), [stats](../engine3/stats.rs/README.md)); new work should target engine3, while this module is documented for completeness and for the historical v2 path.

The module maintains per-process and per-thread statistics across polling iterations, including cycle counters, streak counters, thread handles, ideal processor assignments, and cached priority information.

## Structs

| Name | Description |
|------|-------------|
| [PrimeThreadScheduler](PrimeThreadScheduler.md) | Top-level v2 scheduler struct that owns per-process statistics and hysteresis constants. Provides methods for alive tracking, streak updates, and hysteresis-based thread selection. |
| [ProcessStats](ProcessStats.md) | Per-process state container holding the thread stats map, alive flag, tracking configuration, and process metadata. |
| [IdealProcessorState](IdealProcessorState.md) | Per-thread ideal processor assignment state, tracking current and previous group/number assignments. |
| [ThreadStats](ThreadStats.md) | Per-thread state container with cycle/time counters, handle cache, CPU set pinning, active streak, start address, priority, and ideal processor state. |

## Functions

| Name | Description |
|------|-------------|
| [format_100ns](format_100ns.md) | Formats a 100-nanosecond time value into a human-readable `"seconds.milliseconds s"` string. |
| [format_filetime](format_filetime.md) | Converts a Windows FILETIME value (100ns units since 1601-01-01) into a local date-time string. |

Both functions are `pub(crate)` rather than strictly private: they are shared with the v3 `engine3` module, which ports the v2 `track=N` exit report format verbatim.

## See Also

| Topic | Link |
|-------|------|
| v3 scheduling engine (successor) | [engine3 mod](../engine3/mod.rs/README.md) |
| v3 hysteresis / selection | [engine3 select](../engine3/select.rs/README.md) |
| v3 statistics | [engine3 stats](../engine3/stats.rs/README.md) |
| Configuration constants for thresholds | [ConfigConstants](../config.rs/ConfigConstants.md) |
| Prime thread application logic | [apply_prime_threads](../apply.rs/apply_prime_threads.md) |
| Thread selection pass | [apply_prime_threads_select](../apply.rs/apply_prime_threads_select.md) |
| Thread handle management | [ThreadHandle](../winapi.rs/ThreadHandle.md) |
| Process snapshot data | [ProcessEntry](../process.rs/ProcessEntry.md) |
| Module address resolution | [resolve_address_to_module](../winapi.rs/resolve_address_to_module.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
