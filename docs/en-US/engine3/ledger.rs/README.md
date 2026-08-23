# ledger module (ProcGovernor)

The `ledger` module implements the global core claim registry for the v3 pool engine (DESIGN_V3 section 3.2 rule 2). It records physical core -> owning `(pid, pool index)` across ALL processes, claimed in declaration order, so overlapping pool CPU sets are legal and resolve as an ordered carve-out. A core is claimed by a pool when any of its tier-1 placements uses any of its sibling logicals - the "any core contributing >= 1 slot is claimed for cross-pool exclusion" rule - so two pools never carve the same physical core.

The ledger is pure derived state (config rules x live pids x topology), so it is rebuilt from scratch every loop rather than maintained incrementally. That choice means a process exit automatically frees its cores for later pools, and a config reload needs no special ledger handling. [CoreLedger](CoreLedger.md) is built from claims in [mod.rs::build_ledger](../mod.rs/README.md); [free_cores](CoreLedger_free_cores.md) returns which declared cores a pool may actually use; and [cores_of_pool](cores_of_pool.md) folds flat logical CPU indices down to physical core indices so a pool naming one SMT sibling names the whole physical core.

A source review of this module found no functional bug. The one behavior that can surprise is deliberate: `free_cores` keeps a pool's own claims eligible (so re-deciding the same pool next loop is stable), and the ledger records only a pool's tier-1 placement footprint - never its whole declared set - so a pool that fully overlaps an earlier exclusive pool correctly finds no free cores and does nothing.

## Structs

| Name | Description |
|------|-------------|
| [CoreLedger](CoreLedger.md) | Cross-pool physical-core claim registry: topology core index -> owning (pid, pool index). |

## Methods

| Name | Description |
|------|-------------|
| [CoreLedger::build](CoreLedger_build.md) | Constructs a ledger from an ordered claims list; earlier claims win. |
| [CoreLedger::free_cores](CoreLedger_free_cores.md) | Returns a pool's eligible declared cores: its own claims plus unclaimed cores, minus other pools' claims. |

## Functions

| Name | Description |
|------|-------------|
| [cores_of_pool](cores_of_pool.md) | Folds a pool's flat logical CPU indices down to physical core indices using topology. |

## See Also

| Topic | Link |
|-------|------|
| Ledger builder | [mod.rs::build_ledger](../mod.rs/README.md) |
| Orchestrator | [engine3::apply_rule](../mod.rs/README.md) |
| Tier-1 footprint calculation | [select::tier1_cores_needed](../select.rs/tier1_cores_needed.md) |
| Pool core indexing | [Topology](../../topology.rs/README.md) |
| Collections | [collections.rs](../../collections.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
