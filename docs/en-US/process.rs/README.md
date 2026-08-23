# process module (ProcGovernor)

The `process` module provides a high-performance process snapshot mechanism built on top of `NtQuerySystemInformation(SystemProcessInformation)`. It captures a point-in-time view of all running processes and their threads into reusable buffers, minimizing allocation overhead across polling iterations. The module exposes a [ProcessSnapshot](ProcessSnapshot.md) type that borrows shared state, and a [ProcessEntry](ProcessEntry.md) struct that wraps per-process data including thread arrays parsed from raw kernel structures.

## Statics

| Name | Type | Description |
|------|------|-------------|
| `SNAPSHOT_BUFFER` | `Lazy<Mutex<Vec<u8>>>` | Shared byte buffer used by [ProcessSnapshot::take](ProcessSnapshot.md) to receive raw `SYSTEM_PROCESS_INFORMATION` data from the kernel. Reused across iterations to avoid repeated allocation; dynamically grown when the kernel reports `STATUS_INFO_LENGTH_MISMATCH`. **Do not access directly** - use [ProcessSnapshot](ProcessSnapshot.md). |
| `PID_TO_PROCESS_MAP` | `Lazy<Mutex<HashMap<u32, ProcessEntry>>>` | Shared map of PID to [ProcessEntry](ProcessEntry.md). Cleared at the start of each [ProcessSnapshot::take](ProcessSnapshot.md) call and repopulated for that snapshot. **Do not access directly** - use [ProcessSnapshot](ProcessSnapshot.md). |

Unlike earlier revisions, `ProcessSnapshot` does **not** implement `Drop`. Reclamation is handled inside `take()`: the process map is cleared at the start of each call and the buffer is truncated once a query succeeds. The buffer and map are therefore not zeroed on snapshot drop; they are simply re-used (and re-cleared) by the next `take()`.

## Structs

| Name | Description |
|------|-------------|
| [ProcessSnapshot](ProcessSnapshot.md) | Borrows the shared snapshot buffer and process map, runs the `NtQuerySystemInformation` query, and parses entries into the map. |
| [ProcessEntry](ProcessEntry.md) | Per-process data wrapper containing the `SYSTEM_PROCESS_INFORMATION` record, a pointer to the raw thread array, and the lowercased process name. |

## See Also

| Topic | Link |
|-------|------|
| Snapshot consumer - main loop | [main.rs](../main.rs/README.md) |
| Thread scheduling engine | [PrimeThreadScheduler](../scheduler.rs/PrimeThreadScheduler.md) |
| Process handle management | [ProcessHandle](../winapi.rs/ProcessHandle.md) |
| Configuration application | [apply.rs](../apply.rs/README.md) |
| Windows API wrappers | [winapi.rs](../winapi.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
