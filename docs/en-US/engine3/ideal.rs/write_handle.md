# write_handle function (engine3/ideal.rs)

Returns a thread's write `HANDLE`, preferring full set access then limited set access.

## Syntax

```rust
fn write_handle(ts: &TidState) -> Option<HANDLE>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `ts` | `&TidState` | The thread's runtime state holding the opened handle. |

## Return value

`Some(handle)` when a write-capable handle is available, otherwise `None`.

## Remarks

This is identical in behavior to [actuate.rs::write_handle](../actuate.rs/write_handle.md). It returns `w_handle` (opened with `THREAD_SET_INFORMATION`) when valid, else `w_limited_handle` (opened with `THREAD_SET_LIMITED_INFORMATION`), else `None`.

In this module the write handle is used to call `set_thread_ideal_processor_ex`, which sets the thread's ideal processor. A `None` result means the hint cannot be applied; on a release the record is simply dropped (there is nothing to restore through a handle that cannot set anything).

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Callers** | [apply_ideal](apply_ideal.md), [assign_one](assign_one.md) |
| **Callees** | None |
| **Types** | [TidState](../stats.rs/TidState.md), [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

## See Also

| Topic | Link |
|-------|------|
| Read-handle counterpart | [read_handle](read_handle.md) |
| Actuate module variant | [actuate::write_handle](../actuate.rs/write_handle.md) |
| Thread handle struct | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
