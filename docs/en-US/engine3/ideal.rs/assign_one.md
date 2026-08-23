# assign_one function (engine3/ideal.rs)

Applies a single ideal-processor hint via `SetThreadIdealProcessorEx` and records it in the assigned map. `prev` is the demote restore target captured by the caller.

## Syntax

```rust
fn assign_one(
    pid: u32,
    tid: u32,
    name: &str,
    flat: u32,
    group: u16,
    number: u8,
    prev: (u16, u8),
    assigned: &mut HashMap<u32, IdealAssign>,
    ts: &mut TidState,
    result: &mut ApplyConfigResult,
    module: &str,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process ID of the target process. |
| `tid` | `u32` | The thread ID. |
| `name` | `&str` | Process name, used in log lines and error dedup. |
| `flat` | `u32` | The flat logical CPU index being assigned. |
| `group` | `u16` | Processor group of the target CPU. |
| `number` | `u8` | Processor number within the group. |
| `prev` | `(u16, u8)` | The `(group, number)` to restore on a later demote. |
| `assigned` | `&mut HashMap<u32, IdealAssign>` | This rule's persistent tid-to-IdealAssign map. |
| `ts` | `&mut TidState` | The thread's runtime state (for the write handle). |
| `result` | `&mut ApplyConfigResult` | Accumulator for change and error messages. |
| `module` | `&str` | The thread's start module, for log lines. |

## Return value

This function does not return a value. Changes and errors are recorded in `result`, and the `assigned` map is updated in place on success.

## Remarks

### Why `prev` is a parameter

The caller [apply_ideal](apply_ideal.md) already captures the OS ideal at first touch (or reuses a stored `prev` on re-assignment or read failure). Passing it in keeps `assign_one` a single-syscall helper that never needs to query the OS for the restore target, which would add a `GetThreadIdealProcessorEx` call on every assignment.

### Success path

On `set_thread_ideal_processor_ex` success, the function inserts an `IdealAssign { cur_flat: flat, prev_group: prev.0, prev_number: prev.1 }` into `assigned` and logs an `ideal cpu X (group G)` change line. `cur_flat` is recorded as the keep-pass comparison key for the next loop.

### Failure path

On failure, `stats::log_win_error` records the error and nothing is inserted, so the hint is retried next loop. This is in contrast to a release, whose record is dropped even on failure so a persistent access-rights problem is not retried forever.

### No write handle

If `write_handle(ts)` returns `None`, the function returns without inserting. The hint cannot be applied, so no record is made and it is retried next loop.

### `prev` defaulting

When the OS ideal could not be read, the caller passes the target itself as `prev` (that is, `(group, number)`). A later restore then sets the same value, which is a harmless no-op.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Caller** | [apply_ideal](apply_ideal.md) |
| **Callees** | [write_handle](write_handle.md), [stats::log_win_error](../stats.rs/log_win_error.md), `set_thread_ideal_processor_ex` ([winapi](../../winapi.rs/README.md)) |
| **Win32 API** | `SetThreadIdealProcessorEx` |
| **Privileges** | `THREAD_SET_INFORMATION` or `THREAD_SET_LIMITED_INFORMATION` (write handle) |

## See Also

| Topic | Link |
|-------|------|
| Caller | [apply_ideal](apply_ideal.md) |
| Assigned hint struct | [IdealAssign](IdealAssign.md) |
| Decision computation | [decide_ideal](decide_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
