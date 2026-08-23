# pool_n function (engine3/select.rs)

The selection size for a pool: the explicit `n=` override if present, else `floor(C * ratio)` over the pool's declared core count. It is the answer to "how many threads does this pool pick", and it is separate from the tier-1 capacity in `place`, which decides how many of those are pinned vs float.

## Syntax

```rust
pub fn pool_n(pool: &Pool, declared_core_count: usize) -> usize
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pool` | `&Pool` | The pool whose `n`/`ratio` apply. |
| `declared_core_count` | `usize` | The number of physical cores the pool declared (`C`). |

## Return value

`usize` -- the number of threads to select.

## Remarks

### ratio to n derivation

The default is `floor(C * ratio)`. This is the design 3.1 sizing rule and it is the source of the fractional-ratio behavior: `C=2, ratio=2.7` -> `floor(5.4) = 5`, so the pool selects 5 threads. Only 4 of those are tier-1 (tier-1 capacity = `C * floor(ratio) = 2 * 2 = 4`); the 5th floats as tier-2. `n` sizes selection, `k = floor(ratio)` sizes tier-1 capacity, and the gap between them is the float population.

### Why `n` survives as an override

`ratio >= 1` cannot express "fewer threads than cores". The design's exclusive main-thread case -- one thread on an 8-core pool -- needs `n=1`, which is impossible with `ratio=1.0` (that picks 8). So `n=` exists as the single place a pool can be smaller than its core count (design 3.2 rule 3).

### Ledger starvation must NOT shrink n

`n` is computed over the **declared** core count, not the ledger-reduced free count. The design is explicit: shrinking is expressed through tier-1 capacity (`free * k`), so the excess selected threads still float as tier-2 instead of vanishing from the selection entirely. If `n` itself shrank, a pool starved by the ledger would silently select fewer threads than it should, dropping demand instead of floating it. The `place` uniform-overflow rule consumes the resulting floaters.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule`, `tier1_cores_needed` |
| **Callees** | None |
| **Dependencies** | [Pool](../../config3/mod.rs/Pool.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Uses n to size selection | [select_top](select_top.md) |
| Uses n for the footprint | [tier1_cores_needed](tier1_cores_needed.md) |
| Tier capacity vs n | [place](place.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
