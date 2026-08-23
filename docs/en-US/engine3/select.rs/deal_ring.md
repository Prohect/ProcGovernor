# deal_ring function (engine3/select.rs)

Builds the pool's DEAL SEQUENCE ring from its free physical cores. The ring is the SMT-transposed order of logical cpus: all free cores' first SMT siblings in pool order, then all second siblings, and so on. With hyper-threading off there is only one sibling per core, so the ring is just the cores in order.

## Syntax

```rust
fn deal_ring(free: &[FreeCore]) -> Vec<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `free` | `&[FreeCore]` | The pool's eligible physical cores (already ledger- and mask-filtered). |

## Return value

`Vec<u32>` -- the logical cpu ids laid out in transposed ring order. Empty if `free` is empty.

## Remarks

### Why transpose

Dealing `span` consecutive slots from a transposed ring is what lands a span-2 thread on **two different physical cores** whenever the ring allows. Without the transpose, a span-2 assignment would take two siblings of one core (two hyperthreads) instead of one sibling from each of two cores. The transposed order guarantees a span-2 thread gets full-core capacity: `[smt0(smt1), smt0(smt2), smt0(smt3), smt1(smt1), smt1(smt2), smt1(smt3)]`.

### The reference vectors

These are the design's original examples, pinned verbatim by the tests:

- HT off, pool cores `(5)(6)(7)`, span=2 -> ring `[5,6,7]`, so the windows are `{5,6}`, `{5,7}`, `{6,7}`.
- HT on, physical cores `(5,6)(7,8)(9,10)`, span=2 -> transposed ring `[5,7,9,6,8,10]` (all smt0 first), so a span-2 thread lands on two distinct cores: `{5,7}`, `{9,6}`, `{8,10}`.

The ring is modular in `place`: demand beyond the ring length wraps and shares (for ratio > 1 or `n * span > ring_length`), exactly as the design's reference vectors do. A ring shrunk below `span` by ledger/mask filtering dedupes to what is left.

### Module-private

`deal_ring` is a helper for `place` and is intentionally not public: the placement policy is the single entry point, and exposing the raw ring would let callers bypass the sticky/debounce logic that `place` layers on top.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `place` |
| **Callees** | None |
| **Dependencies** | [FreeCore](FreeCore.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Consumes the ring | [place](place.md) |
| Ring source cores | [FreeCore](FreeCore.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
