# apply_demotes function (engine3/actuate.rs)

Executes one pool's demote diff. For each thread that was placed last loop but is no longer selected this loop, it clears the thread's selected CPU set via `SetThreadSelectedCpuSets` with an empty set (returning the thread to the default set) and restores the original priority via `SetThreadPriority`. The recorded placement is removed regardless of whether the clear succeeds.

## Syntax

```rust
pub fn apply_demotes(pid: u32, name: &str, demoted: &[u32], state: &mut PidState, dry_run: bool, result: &mut ApplyConfigResult)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process ID of the target process. |
| `name` | `&str` | Process name, used in log lines and error dedup. |
| `demoted` | `&[u32]` | TIDs to demote, produced by [select::demote_diff](../select.rs/demote_diff.md). |
| `state` | `&mut PidState` | Engine runtime state; `placed` is cleared here and `threads` is read. |
| `dry_run` | `bool` | When `true`, logs the would-be demote without any syscall or mutation. |
| `result` | `&mut ApplyConfigResult` | Accumulator for change and error messages. |

## Return value

This function does not return a value. All changes and errors are recorded in `result`, and the placement entries are removed from `state.placed`.

## Remarks

### Demote source

`demoted` comes from [select::demote_diff](../select.rs/demote_diff.md), which returns threads that are live (still present in this loop's snapshot) and were placed last loop but are not selected this loop. Dead threads are excluded upstream because their handles are already gone - there is nothing to restore through a dead handle.

### CPU-set clear

For each tid, the write handle is obtained via [write_handle](write_handle.md). `SetThreadSelectedCpuSets(w_handle, &[])` clears the thread's selected CPU set, reverting it to the process default set. On success a `demoted` change line is logged; on failure `stats::log_win_error` records the error. Either way the recorded placement is dropped, mirroring v2's behavior of clearing `pinned_cpu_set_ids` on failure. This is the important design choice: a persistent clear failure (usually access rights) is not retried every loop.

### Priority restore

Before removing the placement, the function reads the prior applied priority from `state.placed`. If one was set (i.e. the thread had been tier 1 and boosted) and the original priority was captured, `SetThreadPriority` restores it. A restore failure is logged; the placement is still removed.

### Handle-less threads

If the thread's state is gone (`get_mut` returns `None`) or the thread has no write handle, the placement is removed and the thread is skipped. There is nothing to clear or restore through a missing handle.

### Dry-run

When `dry_run` is `true`, the function logs a `would demote` line and continues, performing no syscalls and not mutating `state.placed`.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Callers** | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| **Callees** | [write_handle](write_handle.md), [stats::module_of](../stats.rs/module_of.md), [stats::log_win_error](../stats.rs/log_win_error.md) |
| **Win32 APIs** | `SetThreadSelectedCpuSets`, `SetThreadPriority` |
| **Privileges** | `THREAD_SET_INFORMATION` or `THREAD_SET_LIMITED_INFORMATION` (write handle) |

## See Also

| Topic | Link |
|-------|------|
| Demote diff decision | [select::demote_diff](../select.rs/demote_diff.md) |
| Placement application | [apply_pool](apply_pool.md) |
| Placement record | [Placed](../stats.rs/Placed.md) |
| Priority type | [ThreadPriority](../../priority.rs/ThreadPriority.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
