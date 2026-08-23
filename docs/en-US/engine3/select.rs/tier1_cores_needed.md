# tier1_cores_needed function (engine3/select.rs)

The number of physical cores a pool claims in the global core ledger -- exactly its tier-1 placement footprint (design 3.2 rule 2). The deal ring touches one slot per core before revisiting any, so `t1` tier-1 threads x `span` slots occupy `min(C, t1 * span)` distinct cores; this function computes that count.

## Syntax

```rust
pub fn tier1_cores_needed(pool: &Pool, declared_core_count: usize) -> usize
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pool` | `&Pool` | The pool whose `ratio`/`n`/`span` define the footprint. |
| `declared_core_count` | `usize` | The number of physical cores the pool declared (`C`). |

## Return value

`usize` -- how many of the pool's declared cores its tier-1 placement will occupy (`<= declared_core_count`).

## Remarks

### The formula

`k = max(1, floor(ratio))`, `t1 = min(pool_n(pool, C), C * k)`, and the answer is `min(C, t1 * span)`. The `max(1)` guards hand-built `Pool`s, since the parser enforces `ratio >= 1.0` and `span >= 1`.

- `t1` is the count of tier-1 threads (bounded by tier-1 capacity `C*k`).
- `t1 * span` is the total logical-slot demand of those threads.
- Because the deal ring visits every core's first sibling before any second sibling, `t1` tier-1 threads spread over as many distinct cores as their slots allow, capped at `C`. So the footprint is `min(C, t1 * span)`.

### Why it matters

`build_ledger` uses this to claim cores for the pool in the cross-process ledger. The claim is the pool's **tier-1 placement footprint**, never its whole declared set. Claiming the whole set starves every later pool that legitimately overlaps it: the design's own `game.exe` example (three pools on `pcores`, design 3.2 rule 2) only works when an `n=1` exclusive pool reserves ONE core and leaves the rest. Tier-2 floaters claim nothing because they share the tier-1 cores by construction.

### Representative footprints (pinned by tests)

- `n=1` on 12 cores -> 1 (exclusive single thread claims one core, not all 12).
- `ratio=2.0, n=4` on 2 cores -> 2 (both cores).
- `ratio=2.7` (no n) on 2 cores -> 2 (tier-1 fills both cores; the floater claims nothing extra).
- `ratio=1.0` (no n) on 3 cores -> 3 (full declared set).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::build_ledger` |
| **Callees** | `pool_n` |
| **Dependencies** | [Pool](../../config3/mod.rs/Pool.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Sizing helper | [pool_n](pool_n.md) |
| Claim consumer | [build_ledger](../mod.rs/build_ledger.md) |
| Ledger type | [CoreLedger](../ledger.rs/CoreLedger.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
