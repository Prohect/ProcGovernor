# Engine::drop_process_by_pid method (engine3/stats.rs)

Removes a process: closes its thread handles, drops its module cache, and prints the `track=N` exit report first (the report needs both the threads and the module cache). It is the teardown half of the per-pid lifecycle, called for a pid that was not re-marked alive in a loop (exited).

## Syntax

```rust
pub fn drop_process_by_pid(&mut self, pid: u32)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process id to remove. |

## Return value

This method returns `()`. Effects are in `self.pids` (the entry removed) and the log (the track report, if any).

## Remarks

The implementation is a verbatim port of v2's `PrimeThreadScheduler::drop_process_by_pid`:

1. Remove the pid from `self.pids`. If it was not present, return immediately.
2. If `track != 0`, build and log a report of the top `track` threads by `last_cycles`, descending. Each entry includes the thread id, cycle count, start-address module name, and (when available) the snapshot row's `KernelTime`, `UserTime`, `CreateTime`, `WaitTime`, client id, priority, base priority, context switches, thread state, and wait reason.

The report is printed **before** `drop_module_cache` and before the `PidState` is dropped, because `resolve_address_to_module` needs the module cache and the thread's `start_address`, which live on the `TidState` rows. Dropping the cache first would make the module names resolve to blank.

After the report (or if `track == 0`):

- `drop_module_cache(pid)` releases the process's cached module enumeration.
- The `PidState` is dropped, which drops each `TidState`. Each `TidState`'s `handle` is a `ThreadHandle` whose `Drop` closes the underlying Windows handle -- so there is no explicit handle-free code.

### Why the shift report matters

v2 only reported on process death. With bounded loop runs, tracked pids usually outlive the loop, so `shutdown_reports` is the only place their report can be observed. `drop_process_by_pid` is the shared teardown both code paths use, so they cannot disagree on report format.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs` loop (exited pids), `shutdown_reports` |
| **Callees** | `resolve_address_to_module`, `format_100ns`, `format_filetime`, `log_message`, `drop_module_cache` |
| **Dependencies** | [PidState](PidState.md), [TidState](TidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Sweep source | [Engine::reset_alive](Engine_reset_alive.md) |
| End-of-run sweep | [Engine::shutdown_reports](Engine_shutdown_reports.md) |
| v2 equivalent | [PrimeThreadScheduler::drop_process_by_pid](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
