# build_ledger function (engine3/mod.rs)

Builds this loop's global core ledger from the v3 rules, the topology, and the live process set. The ledger records which physical core is owned by which (pid, pool) so that overlapping pool cpu sets resolve as an ordered carve-out across all processes (design 3.2 rule 2). It is rebuilt from scratch every loop, so a process exit frees its cores for later pools with zero incremental bookkeeping.

## Syntax

```rust
pub fn build_ledger(rules: &[Rule3], topo: &Topology, pids_and_names: &[(u32, &str)]) -> CoreLedger
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `rules` | `&[Rule3]` | The v3 rules in declaration order. |
| `topo` | `&Topology` | Detected topology, used to fold flat logical cpus into physical core indices. |
| `pids_and_names` | `&[(u32, &str)]` | Live process (pid, name) pairs from this loop's snapshot. |

## Return value

`CoreLedger` -- a map from phys-core index to owning `(pid, pool_idx)`, or `CoreLedger::default()` if no rule declares pools.

## Remarks

The claim order is deliberately deterministic so the result never depends on snapshot map iteration order:

1. Iterate rules in declaration order (design 3.2 rule 2 dominates).
2. Within a rule, collect the pids whose names match, sort them ascending, and iterate in that order.
3. Within a pid, iterate that rule's pools in declaration order.

For each (pid, pool) it computes `needed = select::tier1_cores_needed(pool, declared.len())` and claims the first `needed` cores of the pool's declared set. `declared` comes from `ledger::cores_of_pool`, which folds the pool's flat logical cpu list into its physical core indices (the allocation unit is the physical core).

**Why only the tier-1 footprint, not the whole declared set.** Claiming the whole declared set starves every later pool that legitimately overlaps it. Live E2E showed two pools on cores (16,17,18) where a small exclusive `n=1` pool reserved all three and the later pool logged "no free cores". The ordered carve-out pattern depends on an exclusive pool leaving the rest, so "cores taken by a pool" must mean only the cores its tier-1 placements actually occupy. Tier-2 floaters claim nothing: they share the tier-1 cores by construction.

**Why the first `needed` declarations.** `select::place` deals free cores in the order `CoreLedger::free_cores` returns them (the pool's declared order, lowest-indexed first), so the first `needed` declared cores are generally the ones the placement will occupy. `tier1_cores_needed` returns `min(declared, t1 * span)`, where `t1 = min(pool_n, declared * k)` and `k = max(1, floor(ratio))`; that is exactly the number of distinct physical cores the deal ring will touch for the pool's tier-1 threads.

Only live processes claim. `pids_and_names` comes from this loop's snapshot, so a process that exited is simply absent and its cores are free for later pools.

### Known consistency caveat

The `first needed declared cores` invariant assumes the low-indexed declared cores are still free when the pool claims them. When a lower declared core was already claimed by an earlier pool, the claim list still names that lower core (which `CoreLedger::build` silently drops via first-claim-wins) instead of substituting the next free core. In that overlap case the ledger can under-claim a pool's actual placement footprint (the pool places on a higher free core it did not claim), which could let a still-later pool overlap that core. This is latent and mostly invisible in the intended ordered carve-out; it is noted here as the one place where the comment's assumption is not airtight.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` main loop (per loop, when a runtime3 exists) |
| **Callees** | `ledger::cores_of_pool`, `select::tier1_cores_needed`, `CoreLedger::build` |
| **Dependencies** | [Rule3](Rule3.md), [Topology](../../topology.rs/Topology.md), [CoreLedger](../ledger.rs/CoreLedger.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Ledger type built | [CoreLedger](../ledger.rs/CoreLedger.md) |
| Footprint formula | [tier1_cores_needed](../select.rs/tier1_cores_needed.md) |
| Claim consumer | [apply_rule](apply_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
