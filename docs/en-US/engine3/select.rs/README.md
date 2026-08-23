# select module (ProcGovernor)

The `select` module is the pure pool decision core of engine3 (DESIGN_V3.md sections 3.1 and 3.2): candidate building, hysteresis selection, and two-tier deal-ring placement. Everything here is **handle-free and syscall-free** so the whole decision path is unit-testable; the actuators in `actuate.rs` only execute what these functions return. This is what makes engine3's decisions auditable without touching Windows: given a set of measured threads, a pool's policy, and the free physical cores, the module produces a concrete placement plan.

The module answers three questions per pool: which threads qualify (hysteresis), where they land (tier-1 pinned vs tier-2 float), and which previously-placed threads lost their slot. It also owns the placement policy math -- ratio to tier-1 capacity, span to deal-ring slots, and the claim footprint used by the cross-process ledger.

## Structs

| Name | Description |
|------|-------------|
| [Cand](Cand.md) | One measured thread inside a pool's candidate set, with its delta, keep-pass eligibility, and a tier-2 starvation flag. |
| [FreeCore](FreeCore.md) | A physical core the pool may use this loop, with its (possibly affinity-mask-filtered) logical indices. |

## Enums

| Name | Description |
|------|-------------|
| [Tier](Tier.md) | Where a selected thread ends up: pinned to a dealt logical-cpu set (`Tier1`) or floating over the pool's full free core set (`Tier2`). |

## Functions

| Name | Description |
|------|-------------|
| [build_candidates](build_candidates.md) | Builds one pool's candidate set: measured threads matching the `on=` filter, minus threads placed by earlier pools. |
| [matched_on](matched_on.md) | Finds the first `on=` item matching a module string; its optional `!prio` overrides the pool policy for tier 1. |
| [tier1_prio](tier1_prio.md) | Computes the tier-1 priority target from the module match and the pool's prio policy. |
| [update_streaks](update_streaks.md) | Advances hysteresis streaks for one (pid, pool) candidate set. |
| [select_top](select_top.md) | Top-n hysteresis selection: keep-pass first, then promote-pass. |
| [deal_ring](deal_ring.md) | Builds the pool's SMT-transposed deal ring from the free cores (module-private). |
| [place](place.md) | Two-tier placement: tier-1 capacity, incumbently-debounced deal, sticky slot set, tier-2 overflow. |
| [demote_diff](demote_diff.md) | Computes which previously-placed threads lost their slot and must be unpinned. |
| [pool_n](pool_n.md) | Selection size for a pool: explicit `n` override else `floor(C * ratio)`. |
| [tier1_cores_needed](tier1_cores_needed.md) | The pool's tier-1 placement footprint in physical cores, for the global ledger claim. |

## See Also

| Topic | Link |
|-------|------|
| Design sections 3.1/3.2 | [DESIGN_V3.md](../../../../DESIGN_V3.md) |
| Engine module | [engine3](../mod.rs/README.md) |
| Decision consumer | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| Placement actuator | [actuate.rs](../actuate.rs/README.md) |
| Core ownership | [ledger.rs](../ledger.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
