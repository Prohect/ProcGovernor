# live_tids function (engine3/stats.rs)

A quiet helper that returns the set of live thread ids from a thread snapshot. It is used by `apply_rule` to build the live set for demoting dead threads, and by the ideal layer to know which threads still exist.

## Syntax

```rust
pub fn live_tids(threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>) -> HashSet<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `threads_map` | `&HashMap<u32, SYSTEM_THREAD_INFORMATION>` | This loop's thread snapshot for the process. |

## Return value

`HashSet<u32>` -- the keys of `threads_map`, i.e. the tids alive this loop.

## Remarks

`live_tids` is a one-liner around `iter().map().collect()` but it is factored out because the live set is needed in more than one place and it is easy to get subtly wrong inline (e.g. copying a `HashSet` of `&u32` instead of `u32`). Returning owned `u32` values means callers can pass an owned set to `select::demote_diff` and to the ideal release logic without cloning.

The live set is the source of truth for demotion: `demote_diff` excludes a tid from the demote list unless `live.contains(&tid)`, so a thread whose handle was already dropped (dead) is never demoted through it.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule`, ideal layer |
| **Callees** | None |
| **Dependencies** | None (uses the collections `HashSet`) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Consumer | [demote_diff](../select.rs/demote_diff.md) |
| Manual pruning | [prefetch_cycles](prefetch_cycles.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
