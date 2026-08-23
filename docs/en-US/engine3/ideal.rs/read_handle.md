# read_handle function (engine3/ideal.rs)

Returns a thread's read `HANDLE`, preferring full query access then limited query access.

## Syntax

```rust
fn read_handle(ts: &TidState) -> Option<HANDLE>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `ts` | `&TidState` | The thread's runtime state holding the opened handle. |

## Return value

`Some(handle)` when a read-capable handle is available, otherwise `None`.

## Remarks

This is identical in behavior to [actuate.rs::read_handle](../actuate.rs/read_handle.md). It returns `r_handle` (opened with `THREAD_QUERY_INFORMATION`) when valid, else `r_limited_handle` (opened with `THREAD_QUERY_LIMITED_INFORMATION`), else `None`.

In this module the read handle is used to call `get_thread_ideal_processor_ex` at first touch, which reads the thread's OS ideal with query access only. A `None` result means there is no read access, so the OS ideal cannot be read and the hint is assigned with the target as its own restore target (a later restore is then a no-op).

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Caller** | [apply_ideal](apply_ideal.md) |
| **Callees** | None |
| **Types** | [TidState](../stats.rs/TidState.md), [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

## See Also

| Topic | Link |
|-------|------|
| Write-handle counterpart | [write_handle](write_handle.md) |
| Actuate module variant | [actuate::read_handle](../actuate.rs/read_handle.md) |
| Thread handle struct | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
