# log_open_failure function (engine3/stats.rs)

Logs a thread-handle open failure once per (pid, tid, name). It is the error funnel for `get_thread_handle` callers that cannot open a thread, so a repeated failure does not spam the log every loop.

## Syntax

```rust
pub fn log_open_failure(pid: u32, tid: u32, name: &str, who: &str, start_address: usize, result: &mut ApplyConfigResult)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process id. |
| `tid` | `u32` | Thread id. |
| `name` | `&str` | Process display name. |
| `who` | `&str` | A short caller tag, e.g. the pool name, prefixed into the log line. |
| `start_address` | `usize` | The thread's start address, resolved to a module name for the log. |
| `result` | `&mut ApplyConfigResult` | Error accumulator. |

## Return value

This function returns `()`. Effects are in `result` (an error row, if new) and the log.

## Remarks

The dedup is `is_new_error(pid, tid, name, Operation::OpenThread, 0)`. `is_new_error` tracks which (pid, tid, op) has already been reported, so this failure is logged once and then suppressed until the error clears. The zero error code is deliberate: this is an *invalid handle* outcome rather than a distinct Win32 error, and the message text conveys that.

The message is `"who: [GET_THREAD_HANDLE] Invalid handle pid-tid-name-resolved_module"`. The `who` tag lets the reader see which pool or ideal rule failed to open the thread.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `get_thread_handle` failure paths, ideal/actuate openers |
| **Callees** | `is_new_error`, `resolve_address_to_module` |
| **Dependencies** | [ApplyConfigResult](../../apply.rs/ApplyConfigResult.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Error dedup | [is_new_error](../../logging.rs/is_new_error.md) |
| General Win32 error log | [log_win_error](log_win_error.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
