# decide_ideal function (engine3/ideal.rs)

Pure decision for one ideal rule: computes which `(tid, flat cpu)` hints to apply and which incumbent hints to release. Incumbents that are still selected keep their exact CPU (sticky), so a rank swap among selected threads produces zero syscalls; CPUs freed by dropped incumbents go to newly selected threads in rule-CPU order.

## Syntax

```rust
pub fn decide_ideal(
    selected: &[u32],
    rule_cpus: &[u32],
    current: &HashMap<u32, IdealAssign>,
    live: &HashSet<u32>,
) -> (Vec<(u32, u32)>, Vec<u32>)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `selected` | `&[u32]` | TIDs selected this loop (already capped to `rule_cpus.len()` by `select_top`). |
| `rule_cpus` | `&[u32]` | The rule's flat logical CPU list. |
| `current` | `&HashMap<u32, IdealAssign>` | The rule's current tid-to-IdealAssign map (the hints applied last loop). |
| `live` | `&HashSet<u32>` | TIDs still alive this loop. |

## Return value

A `(Vec<(u32, u32)>, Vec<u32>)` tuple:

- The first element is `assigns`: the ordered list of `(tid, flat_cpu)` hints to apply, one per newly selected thread that does not already hold a still-valid CPU.
- The second element is `releases`: the sorted list of TIDs whose hint should be restored to its previous value.

## Remarks

### Sticky keep-pass

A selected thread whose current hint is still in `rule_cpus` is kept: its CPU is added to `claimed`, so no other thread can receive it. This means a rank swap between two still-selected threads (both keep their CPUs) yields an empty `assigns` and an empty `releases` - the actuator then touches no handle at all. This is the CPU-level analogue of a pool's sticky placement and is why the keep-pass stays zero-syscall.

### Freed CPUs in rule-CPU order

`free` is `rule_cpus` minus `claimed`. Assignments are made by iterating `selected` in order and, for each thread that is not kept, handing out the next free CPU (`free[fi]`, advancing `fi`). The result is deterministic and follows the rule's CPU order, which is what makes the fresh-assignment test's `assigns == vec![(10, 5), (11, 6)]` true.

### Releases and the dead-incumbent rule

`releases` collects every entry in `current` whose TID is live and not selected. A dead incumbent (not in `live`) is deliberately not released: its handle is gone, so there is nothing to restore through a dead handle. This is the `dead_incumbent_is_not_released_through_a_dead_handle` case.

### Redealing a CPU that left the rule set

An incumbent whose `cur_flat` is no longer in `rule_cpus` is not "kept", so it is treated as needing a fresh CPU and receives one from `free` in order. This is the `incumbent_whose_cpu_left_the_rule_set_is_redealt` case.

### Purity

The function is handle-free and syscall-free, like the rest of the select layer, so the whole decision path is unit-testable without touching Windows.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Caller** | [engine3::apply_rule](../mod.rs/apply_rule.md) |
| **Callees** | None (pure) |
| **Types** | [IdealAssign](IdealAssign.md) |

## See Also

| Topic | Link |
|-------|------|
| Decision execution | [apply_ideal](apply_ideal.md) |
| Assigned hint struct | [IdealAssign](IdealAssign.md) |
| Selector | [select::select_top](../select.rs/select_top.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
