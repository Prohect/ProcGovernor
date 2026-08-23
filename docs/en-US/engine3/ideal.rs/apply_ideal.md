# apply_ideal function (engine3/ideal.rs)

Executes one ideal rule's decision. It applies `SetThreadIdealProcessorEx` hints to newly assigned threads and restores the previous ideal for released threads, with a zero-syscall keep-pass for threads whose applied hint still matches the decision.

## Syntax

```rust
pub fn apply_ideal(
    pid: u32,
    name: &str,
    rule_cpus: &[u32],
    assigns: &[(u32, u32)],
    releases: &[u32],
    assigned: &mut HashMap<u32, IdealAssign>,
    threads: &mut HashMap<u32, TidState>,
    dry_run: bool,
    result: &mut ApplyConfigResult,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process ID of the target process. |
| `name` | `&str` | Process name, used in log lines and error dedup. |
| `rule_cpus` | `&[u32]` | The rule's flat logical CPU list. |
| `assigns` | `&[(u32, u32)]` | `(tid, flat)` hints to apply, from [decide_ideal](decide_ideal.md). |
| `releases` | `&[u32]` | TIDs whose ideal should be restored, from `decide_ideal`. |
| `assigned` | `&mut HashMap<u32, IdealAssign>` | This rule's persistent tid-to-IdealAssign map (taken out of `PidState` by the caller to satisfy the borrow checker). |
| `threads` | `&mut HashMap<u32, TidState>` | The process's live thread states. |
| `dry_run` | `bool` | When `true`, logs the would-be change without any syscall. |
| `result` | `&mut ApplyConfigResult` | Accumulator for change and error messages. |

## Return value

This function does not return a value. Changes and errors are recorded in `result`, and the rule's `assigned` map is updated in place.

## Remarks

### Zero-syscall keep-pass

For each `(tid, flat)` in `assigns`, if `assigned[tid].cur_flat == flat` the thread is skipped entirely. The hint is already applied, so no `SetThreadIdealProcessorEx` call is made.

### Group-aware mapping

For each non-kept assignment, `flat_to_gn(flat)` resolves the flat index to a `(group, number)` via the CPU-set enumeration. This is the v2 bug-4 fix: v2 hardcoded group 0, so on multi-processor-group systems every hint was steered to the wrong group. Here the true group and number are read from `cpuset_group_and_indices`. If the flat index has no mapping, the thread is skipped (it cannot be steered).

### First-touch baseline

On the first time a thread is assigned, the OS ideal is read through the read handle via `get_thread_ideal_processor_ex`. If that ideal falls inside `rule_cpus` and is not already claimed by another assigned hint, the thread is claimed in place - v2's lazy set: a matching hint is as good as an applied one, and no syscall is needed. If it does not qualify, the `(group, number)` read from the OS becomes the `prev` restore target and `assign_one` applies the new hint. A failed read does not block assignment: `prev` defaults to the target itself, which turns the eventual restore into a harmless no-op.

### Re-assignment

On a re-assignment (a thread moved to a new CPU by a later decision) or when the first-touch read failed, the previously stored `prev_group`/`prev_number` is reused as the restore target, so a later restore still returns the thread to its original ideal rather than to an intermediate one.

### Releases

For each released tid that has an assigned entry, the write handle is obtained and `set_thread_ideal_processor_ex(w_handle, prev_group, prev_number)` restores the previous ideal. On failure, `stats::log_win_error` records it. The record is dropped even on failure, so a persistent access-rights failure is not retried every loop (v2 demote parity). If the thread is gone or has no write handle, the record is dropped without a restore (there is nothing to restore through).

### Dry-run

In `dry_run` the function logs `would assign ideal cpu X (group G)` and `would restore ideal cpu N (group G)` lines without performing syscalls and without mutating `assigned`.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Caller** | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| **Callees** | [flat_to_gn](flat_to_gn.md), [gn_to_flat](gn_to_flat.md), [read_handle](read_handle.md), [write_handle](write_handle.md), [assign_one](assign_one.md), [stats::module_of](../stats.rs/module_of.md), [stats::log_win_error](../stats.rs/log_win_error.md), `get_thread_ideal_processor_ex` / `set_thread_ideal_processor_ex` ([winapi](../../winapi.rs/README.md)) |
| **Win32 APIs** | `GetThreadIdealProcessorEx`, `SetThreadIdealProcessorEx` |
| **Privileges** | `THREAD_SET_INFORMATION` or `THREAD_SET_LIMITED_INFORMATION` (write); `THREAD_QUERY_INFORMATION` or `THREAD_QUERY_LIMITED_INFORMATION` (read) |

## See Also

| Topic | Link |
|-------|------|
| Decision computation | [decide_ideal](decide_ideal.md) |
| Assigned hint struct | [IdealAssign](IdealAssign.md) |
| Single assignment | [assign_one](assign_one.md) |
| Flat to group/number | [flat_to_gn](flat_to_gn.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
