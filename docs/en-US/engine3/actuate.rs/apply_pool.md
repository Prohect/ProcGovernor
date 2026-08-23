# apply_pool function (engine3/actuate.rs)

Executes one pool's placements for one process. For each `(tid, Tier)` produced by [select::place](../select.rs/place.md) it computes the desired CPU-set logical indices, opens the thread's write handle, applies the CPU set via `SetThreadSelectedCpuSets`, optionally adjusts a tier-1 thread's priority via `SetThreadPriority`, and records the outcome in `PidState::placed`. Threads whose desired placement already equals the applied one are skipped without a single syscall (keep-pass).

## Syntax

```rust
pub fn apply_pool(
    pid: u32,
    name: &str,
    pool_idx: usize,
    pool: &Pool,
    free: &[FreeCore],
    placements: &[(u32, Tier)],
    delta_of: &HashMap<u32, u64>,
    state: &mut PidState,
    dry_run: bool,
    result: &mut ApplyConfigResult,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process ID of the target process. |
| `name` | `&str` | Process name, used in log lines and error dedup. |
| `pool_idx` | `usize` | Index of the pool within its rule; recorded into `placed`. |
| `pool` | `&Pool` | The pool's configuration, including its `prio` policy. |
| `free` | `&[FreeCore]` | The pool's eligible free cores this loop (logicals already affinity-mask-filtered). |
| `placements` | `&[(u32, Tier)]` | Output of `select::place`: tid and its tier assignment. |
| `delta_of` | `&HashMap<u32, u64>` | Cycle deltas for the log lines. |
| `state` | `&mut PidState` | Engine runtime state; `placed` and `threads` are read/written here. |
| `dry_run` | `bool` | When `true`, logs the would-be change without any syscall or mutation. |
| `result` | `&mut ApplyConfigResult` | Accumulator for change and error messages. |

## Return value

This function does not return a value. All changes and errors are recorded in `result`, and placement state is written into `state.placed`.

## Remarks

### Desired ids

[desired_ids](desired_ids.md) converts the placement into the desired logical index list: a `Tier::Tier1(slots)` forwards its dealt slot set verbatim (by `select::place`'s contract it is already a subset of `free`'s logicals), while a `Tier::Tier2` floats over the logicals of every free core. If the list is empty, or a thread has no state entry, or it has no write handle, the thread is skipped (a failed open was already logged during prefetch).

### Keep-pass (zero-syscall)

When `state.placed` already holds an entry for the tid with the same tier, the same `applied_ids`, and the same `prio_applied` as this placement's desired values, the thread is skipped entirely. The existence of a `placed` entry implies the original priority was captured at first touch, so the tier-1 priority target is computable here without touching the OS.

### CPU-set application

The desired logical indices are converted to opaque CPU-set ids by `cpusetids_from_indices` and passed to `SetThreadSelectedCpuSets(w_handle, &cpuids)`. On success, the ids are read back through `indices_from_cpusetids` to produce the canonical `applied` set (sorted in flat-index order, matching how `Tier::Tier1` sorts its slots). On failure, `stats::log_win_error` records it and the placement is not recorded, so it is retried next loop.

Windows CPU-set ids are opaque 32-bit values that do not match logical processor numbers. Windows packs the processor group into the low 6 bits of the id and the index within that group above it, so ids from different processor groups never collide. This code never decodes those bits; it round-trips the ids and indexes as opaque values through the `winapi` converters.

### Priority handling

Priority is tier-1 only. The boost is attempted when the pool's `prio` policy is `Boost1` or `Explicit` (i.e. not `None`) or when the thread's matched `on` rule carries a `!prio` override that wins (design: "!prio wins"). The current priority is read through the read handle via `GetThreadPriority`; the sentinel `0x7FFFFFFF` (`THREAD_PRIORITY_ERROR_RETURN`) means the read failed, so no priority work is done. On first touch, whatever priority the thread runs at now is stored as `original_priority` - the single restore target for every later demote and tier1-to-tier2 transition. The target is computed by [select::tier1_prio](../select.rs/tier1_prio.md); `SetThreadPriority` is called only when the target differs from the current value and is not `None`. A failure is logged but `prio_applied` is still set, because an access-rights failure is persistent and retrying it each loop would break the keep-pass.

### Sticky placement

Placements are sticky by construction in `select::place`, so `apply_pool` re-applies a CPU set only when the desired id-set actually changed. A rank change among selected tier-1 threads never repins them - the keep-pass comparison passes and the loop stays zero-syscall.

### Tier transitions

A tier1-to-tier2 transition restores the original priority: `had_prio` is the previously applied priority, the tier-2 branch sets `prio_applied = None`, and if a prior priority existed it is restored with `SetThreadPriority`. This is why tier 2 floats at the original priority by design (design 3.1 rule 2).

### Dry-run

When `dry_run` is `true`, the function logs a `would promote t1 [..]` or `would float t2 [..]` line (using [prio_desc](prio_desc.md) for tier 1) and continues, performing no syscalls and mutating no placement state. Every dry-run loop therefore presents a cold-start view.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Callers** | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| **Callees** | [desired_ids](desired_ids.md), [write_handle](write_handle.md), [read_handle](read_handle.md), [prio_desc](prio_desc.md), [select::tier1_prio](../select.rs/tier1_prio.md), [select::matched_on](../select.rs/matched_on.md), `cpusetids_from_indices`, `indices_from_cpusetids` ([winapi](../../winapi.rs/README.md)), [stats::module_of](../stats.rs/module_of.md), [stats::log_win_error](../stats.rs/log_win_error.md) |
| **Win32 APIs** | `SetThreadSelectedCpuSets`, `GetThreadPriority`, `SetThreadPriority` |
| **Privileges** | `THREAD_SET_INFORMATION` or `THREAD_SET_LIMITED_INFORMATION` (write handle); `THREAD_QUERY_INFORMATION` or `THREAD_QUERY_LIMITED_INFORMATION` (read handle) |

## See Also

| Topic | Link |
|-------|------|
| Placement decision | [select::place](../select.rs/place.md) |
| Tier enum | [Tier](../select.rs/Tier.md) |
| Desired ids helper | [desired_ids](desired_ids.md) |
| Demote counterpart | [apply_demotes](apply_demotes.md) |
| Placement record | [Placed](../stats.rs/Placed.md) |
| Pool config | [Pool](../../config3/mod.rs/Pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
