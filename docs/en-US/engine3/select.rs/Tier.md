# Tier enum (engine3/select.rs)

Where a selected thread ends up after `place`. The enum has exactly two variants, matching design 3.1's two-tier model: a hard tier-1 pin on a dealt logical-cpu set, or a tier-2 float over the pool's full free core set.

## Syntax

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tier {
    Tier1(Vec<u32>),
    Tier2,
}
```

## Members

| Variant | Type | Description |
|---------|------|-------------|
| `Tier1(Vec<u32>)` | `Vec<u32>` | Pinned to a dealt set of logical cpus, stored as flat indices sorted ascending. Sorted because `applied_ids` comes back from the OS in flat-index order and the actuator's zero-syscall keep-pass compares `desired == applied` by vector equality. |
| `Tier2` | -- | Floats over the pool's full free core set at original priority. |

## Remarks

`Tier1` holds the **logical cpu indices** (e.g. `[5, 7]`), not topology core indices. The deal ring emits logicals, and `apply_rule` maps them back to cores only for the ledger footprint; the pin itself is applied to logicals via `SetThreadSelectedCpuSets`.

The sorted inner `Vec` is load-bearing for the keep-pass. The actuator stores the `applied_ids` that Windows reports (flat index order) and compares it to `Tier1`'s stored set. Because both are sorted ascending, `Tier1(vec![5, 7]) == applied` is a plain `Vec` equality with no normalization. Any other ordering would need a sort before every comparison, which would make the keep-pass non-trivial (and error-prone).

The tier boundary is itself a placement policy decision, separate from selection: `place` decides which selected threads get `Tier1` vs `Tier2`. Membership is debounced so a thread whose historical placement was tier-1 keeps that tier even when its rank crosses the `[C*floor(ratio) .. C*ratio]` boundary (see [place](place.md)).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Produced by** | `place` |
| **Consumed by** | `actuate::apply_pool`, `engine3::apply_rule` (for tier-2 starvation detection), `stats::Placed` |
| **Dependencies** | [Placed](../stats.rs/Placed.md) stores a `Tier` |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Decides the tier | [place](place.md) |
| Stored placement | [Placed](../stats.rs/Placed.md) |
| Applies the tier | [actuate::apply_pool](../actuate.rs/apply_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
