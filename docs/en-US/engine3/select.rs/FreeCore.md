# FreeCore struct (engine3/select.rs)

A physical core the pool may use this loop, together with the logical cpu indices it exposes (possibly affinity-mask-filtered). It is the unit of placement: the deal ring works over a slice of `FreeCore`s, and each `Tier1` set is a span of logicals drawn from them.

## Syntax

```rust
#[derive(Debug, Clone)]
pub struct FreeCore {
    pub core_idx: usize,
    pub logicals: Vec<u32>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `core_idx` | `usize` | Index into `Topology::cores` for this physical core. Used for `logical_indices` lookup and for the ledger footprint. |
| `logicals` | `Vec<u32>` | The flat logical cpu indices of the core, in topology order. When the process has a non-zero affinity mask, these are already narrowed to the intersected set. |

## Remarks

`FreeCore` is the handle-free representation of "a core I can actually pin to". `apply_rule` builds it by folding the pool's free topology cores (from the ledger) and mask-filtering each core's logicals. The distinction between `core_idx` and `logicals` matters:

- Placement deals **logicals** (`logicals`), because the OS pin operates on logical cpu sets.
- The ledger and the footprint math operate on **cores** (`core_idx`), because the allocated unit is the physical core (design 3).

Keeping both on one struct avoids re-deriving one from the other later, and avoids a subtle bug where a thread is dealt a logical on a core the process cannot `SetThreadSelectedCpuSets` to -- that would silently confine the thread to the affinity intersection (v2's `filter_indices_by_mask` pattern).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Produced by** | `engine3::apply_rule` (from ledger free cores + mask filter) |
| **Consumed by** | `deal_ring`, `place` |
| **Dependencies** | [Topology](../../topology.rs/Topology.md) (via `core_idx`), [CoreLedger](../ledger.rs/CoreLedger.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Consumed by | [deal_ring](deal_ring.md), [place](place.md) |
| Built in | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| Core ownership | [CoreLedger](../ledger.rs/CoreLedger.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
