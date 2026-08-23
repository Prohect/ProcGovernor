# CoreLedger struct (engine3/ledger.rs)

The cross-pool physical-core claim registry. It maps a topology core index to the `(pid, pool index)` that owns it, so overlapping pool CPU sets across processes resolve as an ordered carve-out rather than a conflict.

## Syntax

```rust
#[derive(Debug, Default)]
pub struct CoreLedger {
    owner: HashMap<usize, (u32, usize)>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `owner` | `HashMap<usize, (u32, usize)>` | Topology core index -> owning `(pid, pool index within its rule)`. Private. |

## Remarks

### What the ledger owns

The claim unit is the physical core, not the logical CPU. A pool claims a core when any of its tier-1 placements uses any sibling logical of that core (design 3: "any core contributing >= 1 slot is claimed for cross-pool exclusion"). Because claims are per physical core, two pools can never carve the same physical core even when their CPU sets overlap heavily.

### Why rebuild from scratch each loop

The ledger is pure derived state: for a given set of config rules, live pids, and topology, it is fully determined. Rebuilding from scratch every loop (in [engine3::build_ledger](../mod.rs/README.md)) avoids incremental bookkeeping that would have to handle process exit, config reload, and pid reuse. A process exit therefore automatically frees its cores for later pools, matching the `ledger_claims_follow_declaration_order_then_pid_order` test.

### Ownership is `(pid, pool_idx)`

The owner value is a `(pid, pool index)` pair rather than just a pool index because the same pool index appears under many pids across processes, and `free_cores` must distinguish "my own claim" (still eligible) from "another process's claim" (excluded). Within one process, different pool indices are also distinct owners, so earlier pools of the same process exclude later ones - the in-process analogue of cross-process carve-out.

### Construction

`owner` is private; the only constructor is [build](CoreLedger_build.md), and the only read access is [free_cores](CoreLedger_free_cores.md). This keeps the registry's invariants encapsulated.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ledger` (`src/engine3/ledger.rs`) |
| **Built by** | [engine3::build_ledger](../mod.rs/README.md) |
| **Consumed by** | [engine3::apply_rule](../mod.rs/README.md) |
| **Callees** | None (data holder) |

## See Also

| Topic | Link |
|-------|------|
| Constructor | [build](CoreLedger_build.md) |
| Eligibility query | [free_cores](CoreLedger_free_cores.md) |
| Logical-to-core folding | [cores_of_pool](cores_of_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
