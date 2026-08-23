# build_candidates function (engine3/select.rs)

Builds one pool's candidate set from the measured threads: those matching the pool's `on=` module-prefix filter, minus threads already placed by earlier pools. It is the first filter a pool applies, and it enforces design 3.2 rule 1 (a thread placed by an earlier pool is invisible to later pools).

## Syntax

```rust
pub fn build_candidates(
    measured: &[(u32, u64, String)],
    placed_pool: &HashMap<u32, usize>,
    pool_idx: usize,
    on: &[(String, Option<ThreadPriority>)],
    starved: &HashSet<u32>,
) -> Vec<Cand>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `measured` | `&[(u32, u64, String)]` | `(tid, delta, module)` for every measured thread this loop. The module string is the lowercased `name.dll+0xOFFSET` form from `resolve_address_to_module`. |
| `placed_pool` | `&HashMap<u32, usize>` | Map of tid -> placing pool index. Must already fold in the decisions made by earlier pools **this** loop, so a thread just selected by an earlier pool is excluded here even before any pin is applied. |
| `pool_idx` | `usize` | The index of the pool this candidate set is for. |
| `on` | `&[(String, Option<ThreadPriority>)]` | The pool's `on=` module-prefix filters; empty means "any thread". |
| `starved` | `&HashSet<u32>` | Tids flagged as starved tier-2 placeholders, carried onto the produced `Cand`s. |

## Return value

`Vec<Cand>` -- the pool's candidate threads, in the same order as `measured` (not yet sorted by delta).

## Remarks

The function honors two exclusions:

1. **Other pools' threads.** `placed_pool.get(&tid)` returning `Some(&p)` with `p != pool_idx` drops the thread. `Some(&p)` with `p == pool_idx` is this pool's own placement, so it is kept as a candidate with `placed = true` -- this is what makes the keep-pass able to retain it.
2. **Module filter.** If `on` is non-empty, the thread's module string must be a prefix-match of at least one `on` entry. Prefix matching works because the module name always comes first in the `name.dll+0xOFFSET` form; a prefix `engine` matches both `engine.dll` and `engine2.dll`. Empty `on` means any thread.

The `module` string is computed only when needed (`apply_rule` sets `needs_modules`), so processes whose pools do not filter on modules skip the module-list walk entirely.

The `starved` flag is threaded through directly: a thread flagged starved by `apply_rule` (tier-2 placed AND runnable) stays marked so `select_top`'s keep-pass can exempt it from the keep threshold.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` (per pool), ideal layer |
| **Callees** | None |
| **Dependencies** | [Cand](Cand.md), [Tier](Tier.md) (starvation is tier-2-only) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Produces | [Cand](Cand.md) |
| Followed by | [select_top](select_top.md) |
| Starvation source | [engine3::apply_rule](../mod.rs/apply_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
