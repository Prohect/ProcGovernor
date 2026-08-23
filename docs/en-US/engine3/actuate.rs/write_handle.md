# write_handle function (engine3/actuate.rs)

Returns the thread's write `HANDLE` to actuate through, preferring full set access then limited set access.

## Syntax

```rust
fn write_handle(ts: &stats::TidState) -> Option<HANDLE>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `ts` | `&stats::TidState` | The thread's runtime state holding the opened handle. |

## Return value

`Some(handle)` when a write-capable handle is available, otherwise `None`.

## Remarks

This mirrors the v2 pattern of preferring a full-access handle and falling back to a limited one. It returns `w_handle` (opened with `THREAD_SET_INFORMATION`) when it is valid, else `w_limited_handle` (opened with `THREAD_SET_LIMITED_INFORMATION`), else `None`.

A `None` result means the best handle prefetch could open was read-only (or there is no handle at all). The open failure was already logged there, so callers simply skip the thread - there is no point retrying an open whose access-rights failure is persistent.

This helper is duplicated in [ideal.rs](../ideal.rs/write_handle.md) because the ideal module sets `SetThreadIdealProcessorEx`, not CPU sets, but the handle choice is identical.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Callers** | [apply_pool](apply_pool.md), [apply_demotes](apply_demotes.md) |
| **Callees** | None |
| **Types** | [TidState](../stats.rs/TidState.md), [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

## See Also

| Topic | Link |
|-------|------|
| Read-handle counterpart | [read_handle](read_handle.md) |
| Thread state | [TidState](../stats.rs/TidState.md) |
| Thread handle struct | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |
| Ideal module variant | [ideal::write_handle](../ideal.rs/write_handle.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
