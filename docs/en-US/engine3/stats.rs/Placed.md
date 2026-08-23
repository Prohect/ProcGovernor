# Placed struct (engine3/stats.rs)

A placement that was successfully applied to the OS. It records the owning pool index, the tier, the applied cpu-set ids, and the priority that was last set for tier-1 threads. Together, `applied_ids` and `prio_applied` define "desired == current", which is what makes the keep-pass zero-syscall at the actuator.

## Syntax

```rust
#[derive(Debug)]
pub struct Placed {
    pub pool_idx: usize,
    pub tier: Tier,
    pub applied_ids: Vec<u32>,
    pub prio_applied: Option<ThreadPriority>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `pool_idx` | `usize` | The pool index that owns this placement. Used to reconstruct the per-pool `current` map in `apply_rule` and to detect tier-2 starvation. |
| `tier` | `Tier` | The tier the thread was placed in. Tier-2 threads are not in the pool's `current` tier-1 map. |
| `applied_ids` | `Vec<u32>` | The cpu-set ids the OS actually accepted (flat index order, sorted ascending). |
| `prio_applied` | `Option<ThreadPriority>` | The priority last set for a tier-1 thread. `None` means untouched (or a tier-2 float). |

## Remarks

### "Desired == current"

The actuator compares the placement it *wants* this loop (from `select::place`) against the stored `Placed`. When `applied_ids` and `prio_applied` match the desired tier-1 set and priority, nothing is written: the keep-pass is zero-syscall. This is why `select::place` returns sorted, flat `Tier1(Vec<u32>)` sets and why `Tier` is `PartialEq` and `Eq` -- the comparison is a plain vector equality.

### Tier-2 has no applied_ids

Tier-2 floaters are not pinned to a specific set, so `applied_ids` is empty and `prio_applied` is `None` (their original priority is retained). `place` records `Tier::Tier2` for them, and the actuator clears/re-applies the pin accordingly.

### Why pool_idx is stored

`apply_rule` rebuilds each pool's `current` map and computes the starvation set by iterating `state.placed` and matching `p.pool_idx == pool_idx`. Storing the pool index on the placement avoids a separate owner map and lets the pool loop filter by ownership in one pass.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Produced by** | `actuate::apply_pool` (on a successful pin) |
| **Consumed by** | `engine3::apply_rule`, `actuate::apply_pool` |
| **Dependencies** | [Tier](../select.rs/Tier.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Tier produced | [Tier](../select.rs/Tier.md) |
| Stored on | [PidState](PidState.md) |
| Written by | [actuate::apply_pool](../actuate.rs/apply_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
