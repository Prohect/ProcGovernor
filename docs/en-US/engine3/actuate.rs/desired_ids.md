# desired_ids function (engine3/actuate.rs)

Computes the desired CPU-set logical index list for a placement: a tier-1 thread pins its dealt slot set, while a tier-2 thread floats over all of the pool's free cores' logicals.

## Syntax

```rust
fn desired_ids(tier: &Tier, free: &[FreeCore]) -> Vec<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `tier` | `&Tier` | The placement tier for the thread. |
| `free` | `&[FreeCore]` | The pool's eligible free cores this loop. |

## Return value

A `Vec<u32>` of flat logical CPU indices to pin the thread to. It is empty when the tier-2 pool has no free cores, which makes the caller skip the thread.

## Remarks

### Tier 1

A `Tier::Tier1(slots)` returns `slots` unchanged. `select::place` already computed this set as flat logical indices that are a subset of the pool's free cores' logicals (its placement contract), so the actuator never re-derives the deal. The slots are sorted ascending, which is what lets the keep-pass compare `desired == applied` by vector equality after the OS returns ids in flat-index order.

### Tier 2

A `Tier::Tier2` concatenates the logicals of every free core. A tier-2 floater spans the entire pool - all logicals of all free cores, not a dealt subset - matching the design's "float over the full remaining pool" rule.

### Empty result

An empty vector means the placement is a no-op: `apply_pool` skips the thread when `ids.is_empty()` (and also when `cpusetids_from_indices` yields an empty id list). This guards a pool that found no free slots.

The returned values are logical CPU indices, not opaque CPU-set ids; the caller converts them via `cpusetids_from_indices` before calling `SetThreadSelectedCpuSets`.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Caller** | [apply_pool](apply_pool.md) |
| **Callees** | None (pure) |
| **Types** | [Tier](../select.rs/Tier.md), [FreeCore](../select.rs/FreeCore.md) |

## See Also

| Topic | Link |
|-------|------|
| Placement application | [apply_pool](apply_pool.md) |
| Placement decision | [select::place](../select.rs/place.md) |
| Tier enum | [Tier](../select.rs/Tier.md) |
| Free core struct | [FreeCore](../select.rs/FreeCore.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
