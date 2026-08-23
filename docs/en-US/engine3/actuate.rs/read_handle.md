# read_handle function (engine3/actuate.rs)

Returns the thread's read `HANDLE`, preferring full query access then limited query access.

## Syntax

```rust
fn read_handle(ts: &stats::TidState) -> Option<HANDLE>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `ts` | `&stats::TidState` | The thread's runtime state holding the opened handle. |

## Return value

`Some(handle)` when a read-capable handle is available, otherwise `None`.

## Remarks

This mirrors [write_handle](write_handle.md) but for read access. It returns `r_handle` (opened with `THREAD_QUERY_INFORMATION`) when valid, else `r_limited_handle` (opened with `THREAD_QUERY_LIMITED_INFORMATION`), else `None`.

The read handle is used by [apply_pool](apply_pool.md) to read the thread's current priority via `GetThreadPriority`, which needs only query access. A `None` result means there is no read access at all (only write), so the priority read is skipped and the boost is not applied - but the CPU-set pin still is.

This helper is duplicated in [ideal.rs](../ideal.rs/read_handle.md) because the ideal module reads the OS ideal via `GetThreadIdealProcessorEx` through the same read handle.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Callers** | [apply_pool](apply_pool.md) |
| **Callees** | None |
| **Types** | [TidState](../stats.rs/TidState.md), [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

## See Also

| Topic | Link |
|-------|------|
| Write-handle counterpart | [write_handle](write_handle.md) |
| Thread state | [TidState](../stats.rs/TidState.md) |
| Thread handle struct | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |
| Ideal module variant | [ideal::read_handle](../ideal.rs/read_handle.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
