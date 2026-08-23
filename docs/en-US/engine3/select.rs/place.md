# place function (engine3/select.rs)

Two-tier placement (design 3.1 plus the 3.2 runtime starvation ruling). It turns a pool's selected threads into concrete tier assignments: a tier-1 thread gets a dealt set of logical cpus, a tier-2 thread floats over the pool's full free core set at original priority. This one function owns the entire placement policy -- tier capacity, the deal ring, tier-membership debounce, sticky slot sets, and the overflow rule.

## Syntax

```rust
pub fn place(selected: &[u32], ratio: f64, span: usize, free: &[FreeCore], current: &HashMap<u32, Vec<u32>>) -> Vec<(u32, Tier)>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `selected` | `&[u32]` | The selected tids, in delta-descending rank order (from `select_top`). |
| `ratio` | `f64` | The pool ratio (`>= 1.0`). `k = floor(ratio)` threads per core in tier 1. |
| `span` | `usize` | Logical cpus per tier-1 thread (`>= 1`). |
| `free` | `&[FreeCore]` | The pool's eligible physical cores this loop. |
| `current` | `&HashMap<u32, Vec<u32>>` | Previous loop's tier-1 placements for this pool (tid -> slot set). Tier-2 incumbents are not in this map. |

## Return value

`Vec<(u32, Tier)>` -- an ordered placement plan `(tid, Tier)` matching the selected order (rank order), tier-1 threads first, then tier-2 floaters.

## Remarks

### Tier-1 capacity and the uniform overflow rule

`k = max(1, floor(ratio))`, `cap = free.len() * k`, and `t1 = min(selected.len(), cap)`. The first `t1` selected threads are candidates for tier-1; the rest float as tier-2. This one rule covers **both** fractional-ratio overflow (the design's `ratio=2.7` example) and ledger starvation (fewer free cores than declared): in both cases the excess selected threads get the same float treatment. `max(1)` guards hand-built `Pool`s (unit tests) but the parser already enforces `ratio >= 1.0` and `span >= 1`.

### Tier-membership debounce

TIER MEMBERSHIP IS DEBOUNCED: a tier-1 incumbent (a key of `current`) that is still selected keeps tier 1 regardless of this loop's rank, and only a fully unselected incumbent frees its slot for the top-ranked challenger. The code picks incumbents first (`filter(|tid| current.contains_key(tid)).take(t1)`), then fills any remaining slots with the top-ranked non-incumbents.

Without this, threads whose workload rotates rank (game worker pools alternating roles) would swap pin+boost / float+restore across the `[C*floor(ratio) .. C*ratio]` boundary every single loop -- observed live on cs2's tier0.dll workers churning every 16s. Selection hysteresis alone cannot stop it because **both** boundary threads stay selected; the tier assignment needs its own keep preference, mirroring the selection keep-pass one level down.

### The deal sequence, skipping kept incumbent slots

Tier-1 slots come from the DEAL RING minus the slots held by kept incumbents. This is the `avail` vector: `ring` filtered to remove `kept_slots`. Skipping kept slots is what prevents double-booking a single free slot while another sits idle after a rank change (a blind ring cursor would deal a newcomer into a just-freed slot while a rank-swapped incumbent still holds another). The j-th new assignment takes `span` slots at position `j*span` mod `avail.len()`, deduping within the set; demand beyond the ring wraps and shares (ratio > 1, or `n*span > ring length`). If incumbents consumed the whole ring, `avail` is empty and the remainder float (never double-book a kept slot).

### Sticky placement (the freshness rule)

Placements are STICKY: a still-selected tier-1 thread keeps its current slot set while every slot of it is still free, i.e. still part of this loop's ring. That is the freshness test `set.iter().all(|s| in_ring.contains(s))`. Rank changes alone never repin -- which is what makes the keep-pass zero-syscall at the actuator (no pin syscall when desired == applied). If a slot was lost to the ledger or the affinity mask, the set is no longer fresh and the thread is re-dealt from the ring; the `kept_thread_losing_a_slot_is_redealt` test pins this.

### Incumbents deal before challengers

When a kept thread must be re-dealt (stale slot), incumbents go first in rank order before challengers, matching the debounce order: an incumbent that lost a slot keeps a lower-numbered ring window, and the challenger takes the next one.

### Edge cases

- Empty `free` (empty ring): every selected thread floats (`Tier2`) on an empty set. The caller (`apply_rule`) normally never reaches `place` with an empty `free` -- it logs a starvation note and skips -- but the guard keeps direct callers (tests) well-defined.
- `span` wider than the ring: the modular wrap revisits a slot and dedupe removes it, so the set is the whole ring (e.g. `span=3` on a 2-slot ring -> `[0,1]`).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` |
| **Callees** | `deal_ring` |
| **Dependencies** | [Tier](Tier.md), [FreeCore](FreeCore.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Ring dealt from | [deal_ring](deal_ring.md) |
| Tier produced | [Tier](Tier.md) |
| Applies the placements | [actuate::apply_pool](../actuate.rs/apply_pool.md) |
| Selection that feeds it | [select_top](select_top.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
