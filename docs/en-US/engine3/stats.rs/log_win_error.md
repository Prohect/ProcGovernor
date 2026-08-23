# log_win_error function (engine3/stats.rs)

Logs a Win32 error for a thread operation, once per (pid, tid, name, operation). It is the error funnel for the actuator's `SetThreadSelectedCpuSets` / `SetThreadPriority` calls and the prefetch's `QueryThreadCycleTime`.

## Syntax

```rust
pub fn log_win_error(pid: u32, tid: u32, name: &str, who: &str, op: Operation, result: &mut ApplyConfigResult)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process id. |
| `tid` | `u32` | Thread id. |
| `name` | `&str` | Process display name. |
| `who` | `&str` | A short caller tag prefixed into the log line. |
| `op` | `Operation` | The operation that failed (drives dedup and the log tag). |
| `result` | `&mut ApplyConfigResult` | Error accumulator. |

## Return value

This function returns `()`. Effects are in `result` (an error row, if new) and the log.

## Remarks

The function:

1. Reads `GetLastError()`.
2. Renders the operation name via `op_name` **before** calling `is_new_error`, because `Operation` is not `Copy` and `is_new_error` consumes it by value.
3. Calls `is_new_error(pid, tid, name, op, error_code)`; on a fresh error, appends a formatted row to `result`.

Dedup is per (pid, tid, name, op): the same operation failing on the same thread every loop is logged once, then suppressed until the error clears. The `op` tag (e.g. `SET_THREAD_SELECTED_CPU_SETS`) and the `who` tag (e.g. a pool name) together identify exactly which enforcement step failed and for which thread.

This function is the single place actuator failures are recorded, so it is what makes the engine's error output self-describing: it names the operation, the Win32 error, the process, the thread, and the reason.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `actuate::apply_pool`, `actuate::apply_demotes`, `prefetch_cycles` |
| **Callees** | `op_name`, `is_new_error`, `error_from_code_win32` |
| **Dependencies** | [Operation](../../logging.rs/Operation.md), [ApplyConfigResult](../../apply.rs/ApplyConfigResult.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Operation tag | [op_name](op_name.md) |
| Error dedup | [is_new_error](../../logging.rs/is_new_error.md) |
| Handle-open variant | [log_open_failure](log_open_failure.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
