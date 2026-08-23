# selected_cpusets function (bin/pg_worker.rs)

Reads one thread's selected CPU sets and renders them as flat logical indices.

## Syntax

```rust
fn selected_cpusets(h: HANDLE) -> String
```

## Parameters

| Parameter | Type | Purpose |
|-----------|------|---------|
| `h` | `HANDLE` | An open handle to the thread to query. |

## Return value

`String` - the thread's selected CPU sets as flat logical indices, e.g. `[0, 4, 8]`, or `[]` when no sets are selected, or `[?]` when the query fails.

## Remarks

The returned indices live in the **flat logical index space** of the `GetSystemCpuSetInformation` enumeration (the same space the governor's config and log lines use). This is a deliberate choice: if `pg_worker` printed raw CPU-set ids instead, the harness would have to translate between two index spaces and could silently mis-compare a pinned core. By mapping here through [`indices_from_cpusetids`](../../winapi.rs/indices_from_cpusetids.md), the printed value is directly comparable to the governor's log.

The API is probed in two calls, mirroring the `GetProcessDefaultCpuSets` probe in `apply.rs`:

1. A `None`-buffer call with an in/out `count`. A successful `None`-buffer call, or an initial `count == 0`, means "this thread has no CPU sets selected" -> return `[]`. This matches the `apply.rs` convention where a successful zero-length query is a valid "nothing selected" answer, not an error.
2. A second call with a buffer sized to `count`. If that call fails, return `[?]` so the harness can tell "could not read" apart from "genuinely empty" - important because an empty set is a *valid* post-demotion state (the governor cleared the pin), not an error.

A `HANDLE` is used rather than a thread id so the API can be called repeatedly on the same cached handle without re-opening the thread every report tick (reopening would drown the report in open/close syscalls).

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | [`main`](main.md) reporter loop |
| **Uses** | [`indices_from_cpusetids`](../../winapi.rs/indices_from_cpusetids.md), [`format_cpu_indices`](../../config.rs/format_cpu_indices.md) |
| **Win32 API** | `GetThreadSelectedCpuSets` |

## See Also

| Topic | Link |
|-------|------|
| Ideal processor mapping | [ideal_flat_index](ideal_flat_index.md) |
| CPU-set -> flat index | [indices_from_cpusetids](../../winapi.rs/indices_from_cpusetids.md) |
| Index formatting | [format_cpu_indices](../../config.rs/format_cpu_indices.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
