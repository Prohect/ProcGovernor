# tier1_prio function (engine3/select.rs)

Computes the tier-1 priority target for a selected thread. It layers the module-level `!prio` override on top of the pool's `prio` policy, and it returns `None` when the policy says "do not touch the priority".

## Syntax

```rust
pub fn tier1_prio(pool: &Pool, on_matched: Option<Option<ThreadPriority>>, original: ThreadPriority) -> Option<ThreadPriority>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pool` | `&Pool` | The pool whose `prio` policy applies. |
| `on_matched` | `Option<Option<ThreadPriority>>` | The already-computed `matched_on` result for the thread's module. |
| `original` | `ThreadPriority` | The thread's original priority, used as the base for `Boost1`. |

## Return value

`Option<ThreadPriority>` -- `Some(level)` to set the priority, or `None` to leave it untouched.

## Remarks

The resolution order is strict:

1. `Some(Some(p))` -- a module `!prio` matched. It wins unconditionally, even over an explicit pool `prio` (design 3, "`!prio` wins", pinned by the `module_bang_prio_wins_over_pool_policy` test).
2. Otherwise, fall back to the pool policy:
   - `Boost1` -> `Some(original.boost_one())` (boost from the thread's own current priority).
   - `None` -> `None` (leave untouched).
   - `Explicit(p)` -> `Some(p)`.

`Boost1` uses the thread's **original** (captured) priority, not its current priority, so re-applying a boost on an already-boosted thread does not ratchet the priority upward over many loops. The original is stored on `TidState::original_priority` at first touch and restored on demote.

Note the policy only affects tier 1. Tier-2 floaters deliberately keep their original priority, which is automatically "slightly lower" whenever tier 1 is boosted -- that is the design's intended priority gradient.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `actuate::apply_pool` |
| **Callees** | `ThreadPriority::boost_one` |
| **Dependencies** | [Pool](../../config3/mod.rs/Pool.md), [PrioPolicy](../../config3/mod.rs/PrioPolicy.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Feeds the module override | [matched_on](matched_on.md) |
| Applies the priority | [actuate::apply_pool](../actuate.rs/apply_pool.md) |
| Restores on demote | [Placed](../stats.rs/Placed.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
