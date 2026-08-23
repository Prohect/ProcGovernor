# ProcessSnapshot struct (process.rs)

Borrows a shared raw buffer and a process map, captures a point-in-time snapshot of all running processes and their threads using `NtQuerySystemInformation(SystemProcessInformation)`, and parses the kernel structures into [ProcessEntry](ProcessEntry.md) records. The struct holds mutable references to the buffer and map for the lifetime of the snapshot, which ties the validity of the parsed `ProcessEntry` raw pointers to the snapshot object.

## Syntax

```rust
pub struct ProcessSnapshot<'a> {
    #[allow(dead_code)]
    buffer: &'a mut Vec<u8>, // SAFETY: pointers into buffer used in unsafe block in ProcessEntry's threads enumeration
    pub pid_to_process: &'a mut HashMap<u32, ProcessEntry>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `buffer` | `&'a mut Vec<u8>` | Mutable reference to the raw byte buffer that holds the `SYSTEM_PROCESS_INFORMATION` linked list returned by `NtQuerySystemInformation`. Reused across iterations via [SNAPSHOT_BUFFER](README.md). Marked `#[allow(dead_code)]` because the field is never read; it is retained purely so the borrow checker ties the snapshot's lifetime to the buffer, preventing another `take()` from reusing the buffer while this snapshot's `ProcessEntry` pointers are live. |
| `pid_to_process` | `&'a mut HashMap<u32, ProcessEntry>` | Mutable reference to the process map populated during `take()`. Keyed by PID, values are [ProcessEntry](ProcessEntry.md) structs. Public so callers can iterate and query processes. |

## Methods

### take

```rust
pub fn take(
    buffer: &'a mut Vec<u8>,
    pid_to_process: &'a mut HashMap<u32, ProcessEntry>,
) -> Result<Self, i32>
```

Captures a snapshot of all processes and threads on the system by calling `NtQuerySystemInformation(SystemProcessInformation)`.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `buffer` | `&'a mut Vec<u8>` | Mutable reference to the byte buffer used to receive the system information. The buffer is grown dynamically if it is too small. Typically sourced from `SNAPSHOT_BUFFER`. |
| `pid_to_process` | `&'a mut HashMap<u32, ProcessEntry>` | Mutable reference to the HashMap that will be populated with process entries. Cleared at the start of each call. Typically sourced from `PID_TO_PROCESS_MAP`. |

**Return value**

`Result<ProcessSnapshot<'a>, i32>` - On success, returns the snapshot guard. On failure, returns the NTSTATUS error code as `i32`.

**Remarks**

- The function calls `NtQuerySystemInformation` in a retry loop. If the call returns `STATUS_INFO_LENGTH_MISMATCH` (NTSTATUS `0xC0000004`, seen as the negative i32 `-1073741820`), the buffer is reallocated to the size indicated by the `ReturnLength` out-parameter (rounded up to an 8-byte boundary), or doubled if `ReturnLength` is zero, then the query is retried.
- If the query returns a negative status other than the mismatch code, the function returns `Err(status)` immediately.
- After a successful call, `buffer.truncate(return_len)` reduces the buffer to the number of bytes actually written by the kernel. `pid_to_process.clear()` is then called, and the buffer is walked as a linked list of `SYSTEM_PROCESS_INFORMATION` structures. Each entry's `NextEntryOffset` field points to the next entry; a zero offset indicates the last entry.
- For each process, a [ProcessEntry](ProcessEntry.md) is constructed via `ProcessEntry::new()`, which extracts the lowercase process name and stores the base pointer to the thread array.

### No Drop implementation

`ProcessSnapshot` intentionally does **not** implement `Drop`. Cleanup happens at the *start* of the next `take()`: that call clears `pid_to_process` before repopulating and truncates the buffer after a successful query. This keeps the hot path allocation-free (the buffer and map are reused) while still guaranteeing that stale `ProcessEntry` pointers are invalidated by the next capture.

The lifetime bound is enforced by the type system through `&'a mut Vec<u8>` and `&'a mut HashMap<...>`, not by a destructor. Because both are mutable borrows, the caller cannot call `take()` again on the same buffer/map until the previous `ProcessSnapshot` is dropped.

## Remarks

`ProcessSnapshot` ties the lifetime of parsed process data to the lifetime of the raw buffer. Because `SYSTEM_PROCESS_INFORMATION.Threads` is a variable-length array appended to each structure, the thread data is only valid while the original buffer is alive. The `&mut` borrows enforce this invariant: the snapshot cannot outlive the shared buffer, and the shared buffer cannot be recycled (via a new `take()`) while the snapshot exists.

### Typical usage

```rust
let mut buffer = SNAPSHOT_BUFFER.lock().unwrap();
let mut map = PID_TO_PROCESS_MAP.lock().unwrap();
let snapshot = ProcessSnapshot::take(&mut buffer, &mut map)?;
// Use snapshot.pid_to_process to iterate processes.
// Dropping the snapshot releases the borrows so the next take() can reuse them.
```

### Buffer growth strategy

| Condition | Action |
|-----------|--------|
| `ReturnLength > 0` | Allocate `((ReturnLength / 8) + 1) * 8` bytes (8-byte aligned ceiling) |
| `ReturnLength == 0` | Double the current buffer capacity |

The initial buffer is 32 bytes (from `SNAPSHOT_BUFFER`), which will always trigger at least one resize on the first call. Subsequent calls reuse the capacity from the previous successful call, so resizes become rare after the first iteration. Note that the loop measures capacity via `buffer.capacity()` (not `len`), and a successful `truncate` keeps the allocated capacity for reuse.

## Requirements

| | |
|---|---|
| **Module** | `src/process.rs` |
| **Callers** | Main polling loop in `src/main.rs` |
| **Callees** | `NtQuerySystemInformation` (ntdll), [ProcessEntry::new](ProcessEntry.md) |
| **NT API** | [NtQuerySystemInformation](https://learn.microsoft.com/en-us/windows/win32/api/winternl/nf-winternl-ntquerysysteminformation) with `SystemProcessInformation` (class 5) |
| **Privileges** | None required for basic enumeration; [SeDebugPrivilege](../winapi.rs/enable_debug_privilege.md) extends visibility to protected processes |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [process.rs](README.md) |
| Process data container | [ProcessEntry](ProcessEntry.md) |
| Thread handle management | [ThreadHandle](../winapi.rs/ThreadHandle.md) |
| Prime thread scheduler | [PrimeThreadScheduler](../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
