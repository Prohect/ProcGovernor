# CoreLedger::build method (engine3/ledger.rs)

Constructs a `CoreLedger` from an ordered list of claims. Each claim is `(pid, pool_idx, Vec<core_ids>)`; the first claim for a given core wins and all later claims for that core are ignored.

## Syntax

```rust
pub fn build(claims: &[(u32, usize, Vec<usize>)]) -> Self
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `claims` | `&[(u32, usize, Vec<usize>)]` | Ordered claims: `(pid, pool index, declared core indices)`. Must be in declaration order (rule order, then pid order, then pool order). |

## Return value

A `Self` (`CoreLedger`) whose `owner` map has one entry per claimed core, pointing to the first owner.

## Remarks

### Declaration order and `or_insert`

The implementation iterates every claim and every core inside it, using `owner.entry(core).or_insert((pid, pool_idx))`. Because `or_insert` keeps the existing value, the very first `(pid, pool_idx)` to mention a core becomes its owner and every later mention is silently ignored. This is exactly what makes the ordered carve-out work: an earlier exclusive pool claims its core first, and a later overlapping pool sees that core as already taken (the game.exe example in design 3.2 rule 2).

### Why claims must be ordered

`build` does not sort anything itself - it trusts the caller to present claims in the intended priority order. [engine3::build_ledger](../mod.rs/README.md) supplies them in rule declaration order, with pids sharing a rule sorted by pid, so the result does not depend on snapshot map iteration order.

### Claim footprint vs whole set

The caller supplies only the pool's tier-1 footprint (the cores its placement will actually occupy), never its whole declared CPU set. This is the "cores taken by a pool" definition from design 3.2 rule 2. Claiming the whole set would starve every later pool that legitimately shares it; the placement fills free cores lowest-first, so the first `needed` declared cores are the ones actually occupied.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ledger` (`src/engine3/ledger.rs`) |
| **Caller** | [engine3::build_ledger](../mod.rs/README.md) |
| **Callees** | None (pure) |
| **Types** | [CoreLedger](CoreLedger.md) |

## See Also

| Topic | Link |
|-------|------|
| Eligibility query | [free_cores](CoreLedger_free_cores.md) |
| Registry struct | [CoreLedger](CoreLedger.md) |
| Logical-to-core folding | [cores_of_pool](cores_of_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
