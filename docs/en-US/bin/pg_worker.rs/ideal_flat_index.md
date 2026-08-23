# ideal_flat_index function (bin/pg_worker.rs)

Maps a thread's ideal `PROCESSOR_NUMBER` to the flat logical index space.

## Syntax

```rust
fn ideal_flat_index(h: HANDLE, group_and_indices: &[(u16, u8)]) -> Option<u32>
```

## Parameters

| Parameter | Type | Purpose |
|-----------|------|---------|
| `h` | `HANDLE` | An open handle to the thread whose ideal processor is read. |
| `group_and_indices` | `&[(u16, u8)]` | Prebuilt enumeration of `(processor group, logical index)` pairs, from [`cpuset_group_and_indices`](../../winapi.rs/README.md). |

## Return value

`Option<u32>` - the flat logical index of the thread's ideal processor, or `None` when the ideal cannot be read or is not found in the enumeration.

## Remarks

The ideal processor reported by `GetThreadIdealProcessorEx` is a `PROCESSOR_NUMBER`, a `(Group, Number)` pair in potentially multi-group systems. The governor, however, keys everything off **flat logical indices** - positions in the `GetSystemCpuSetInformation` enumeration. If `pg_worker` printed the raw `PROCESSOR_NUMBER`, the harness would have to reconcile a group/processor pair against flat indices, and the cross-check would be error-prone on hybrid or multi-socket machines.

This function bridges that gap by reusing the same enumeration `winapi::cpuset_group_and_indices` provides: it finds the position in `group_and_indices` whose `(group, number)` equals the thread's ideal, and returns that position as the flat index. The map is built **once** in [`main`](main.md) and reused for every report tick, so the reporter is not re-enumerating CPU-set information per thread per tick.

`None` covers two distinct cases, both rendered as `?` by the caller: the ideal query failed (the thread handle lacks the needed access), or the ideal pair is not present in the CPU-set enumeration. Presenting both as `?` is honest - the harness cannot distinguish "unknown" from "not a valid ideal", and both mean the cross-check for that field is inconclusive. This mirrors the `[?]` convention in [`selected_cpusets`](selected_cpusets.md).

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | [`main`](main.md) reporter loop |
| **Uses** | [`get_thread_ideal_processor_ex`](../../winapi.rs/get_thread_ideal_processor_ex.md) |
| **Win32 API** | `GetThreadIdealProcessorEx` |

## See Also

| Topic | Link |
|-------|------|
| CPU-set rendering | [selected_cpusets](selected_cpusets.md) |
| Ideal processor query | [get_thread_ideal_processor_ex](../../winapi.rs/get_thread_ideal_processor_ex.md) |
| CPU-set enumeration | [winapi.rs](../../winapi.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
