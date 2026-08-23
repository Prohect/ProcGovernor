# cores_of_pool function (engine3/ledger.rs)

Folds a pool's flat logical CPU indices down to physical core indices using the topology. A core belongs to the pool when ANY of its logicals is listed.

## Syntax

```rust
pub fn cores_of_pool(topo: &Topology, cpus: &[u32]) -> Vec<usize>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `topo` | `&Topology` | Detected topology with per-core SMT sibling logical indices. |
| `cpus` | `&[u32]` | The pool's flat logical CPU indices. |

## Return value

A `Vec<usize>` of topology core indices, in topology order. Empty when `cpus` is empty or maps to no known core.

## Remarks

### Physical-core allocation unit

The design allocates at physical-core granularity (design 3). A pool's `cpus` are flat logical indices; reducing them to core indices is what makes ledger accounting and cross-pool exclusion operate on the unit the scheduler actually splits. Naming one SMT sibling names the whole core, so a pool that lists logical index 1 also owns the core whose sibling is logical index 0 (see the `cores_of_pool_folds_logicals_to_cores` test).

### The `any` test

Each core is included when `core.logical_indices.iter().any(|i| cpus.contains(i))`. This is the "any core contributing >= 1 slot" rule at the core level: one logical is enough to claim the whole physical core for cross-pool exclusion.

### Declaration order preserved

`topo.cores` is sorted by first sibling (stable across runs), so the returned indices are in a deterministic order. The apply path uses this to compute the pool's free cores and then a `FreeCore` list, which `select::place` consumes lowest-first - placing a pool's threads on its lowest-index free cores.

### Mask filtering is applied by the caller

`build_ledger` builds claims from the RAW `pool.cpus` (unfiltered), while `apply_rule` uses mask-filtered `cpus`. This function itself does not take an affinity mask; the distinction is intentional - a process that narrows its own affinity does not donate its declared cores to later pools.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ledger` (`src/engine3/ledger.rs`) |
| **Callers** | [engine3::build_ledger](../mod.rs/README.md), [engine3::apply_rule](../mod.rs/README.md) |
| **Callees** | None (pure read of topology) |
| **Types** | [Topology](../../topology.rs/README.md) |

## See Also

| Topic | Link |
|-------|------|
| Registry struct | [CoreLedger](CoreLedger.md) |
| Constructor | [build](CoreLedger_build.md) |
| Eligibility query | [free_cores](CoreLedger_free_cores.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
