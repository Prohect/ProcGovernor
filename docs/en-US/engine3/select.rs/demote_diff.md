# demote_diff function (engine3/select.rs)

Computes which threads were placed last loop but are not selected this loop, i.e. the threads that must be unpinned. It is the demote pass of design 3.1 rule 3 ("fallen out of selection -> clear cpuset, restore original priority").

## Syntax

```rust
pub fn demote_diff(placed: &HashMap<u32, usize>, selected: &HashSet<u32>, live: &HashSet<u32>) -> Vec<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `placed` | `&HashMap<u32, usize>` | Map of tid -> placing pool index (the loop-start placement snapshot). |
| `selected` | `&HashSet<u32>` | This loop's selected tids across all pools of the rule. |
| `live` | `&HashSet<u32>` | The set of tids still alive in the thread snapshot. |

## Return value

`Vec<u32>` -- the tids to demote, sorted ascending.

## Remarks

The function implements "placed but not selected" as `live.contains(tid) && !selected.contains(tid)`:

- **Dead threads are excluded.** A dead thread's handle is already gone (dropped in `prefetch_cycles`), so there is nothing to restore through it. Including it would attempt a `SetThreadSelectedCpuSets`/priority restore on a dead handle.
- **Mixed per-pool ownership is fine.** `placed` maps a tid to any pool; `selected` is the union across all pools. A thread placed by pool 0 that got unselected this loop is demoted regardless of which pool owned it, since `actuate::apply_demotes` only needs the tid to clear its cpuset and restore its original priority.

`apply_rule` builds `selected_all` by folding in the placements as each pool runs, so `selected` is the full set after all pools, and the final demote diff is computed against the loop-start snapshot `placed_at_start` (captured before any pool ran). This ordering is important: a thread selected by pool 1 is now owned by pool 1 and must not be demoted just because it was unselected from pool 0. Because `selected` is the union, it is not.

The sort is for determinism: the resulting demote list order should not depend on `HashMap` iteration order.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` |
| **Callees** | None |
| **Dependencies** | [Tier](Tier.md) (via the placed map's stored `pool_idx`) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Loop-start snapshot source | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| Applies the demote | [actuate::apply_demotes](../actuate.rs/apply_demotes.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
