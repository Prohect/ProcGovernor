# Topology_ecores method (topology.rs)

Returns the flat logical indices of every E-core physical core. This is the value behind the v3 cpu-spec built-in `ecores`, which lets a config park background work on the efficiency cores by writing `cpus=ecores` instead of enumerating them.

## Syntax

```rust
pub fn ecores(&self) -> Vec<u32>
```

## Parameters

None (`&self`).

## Return value

A `Vec<u32>` of flat logical indices belonging to cores whose `class` is [CoreClass::E](CoreClass.md), sorted ascending. Empty on a homogeneous machine, where there is no `E` tier and every logical cpu is a `P` core.

## Remarks

- ecores is the same helper call as [pcores](Topology_pcores.md) but filtered to `CoreClass::E`. This asymmetry is intentional and important: the homogeneous-machine case yields an empty set, which is the correct v3 semantics (`ecores` selects nothing on a non-hybrid CPU).
- The empty result is specifically why [print_report](print_report.md) cannot use `format_cpu_indices` directly. That helper renders an empty set as `"0"` (the v2 "don't modify" sentinel), which a v3 config would misread as logical cpu 0. The report substitutes `"(empty)"` so pasting the output never selects cpu 0 by accident.
- On a hybrid machine with more than two efficiency tiers, `ecores` includes every core below the top tier, so it can be a larger set than the OS's "E-core" name suggests. This is the documented tradeoff of the binary P/E model: it always describes the majority of cores as efficiency and never invents a third classification.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | [print_report](print_report.md), v3 cpu-expr parser (eventually), pool `cpus=ecores` resolution |
| **Callees** | [indices_of](Topology_indices_of.md) |
| **Dependencies** | [CoreClass](CoreClass.md), [PhysCore](PhysCore.md) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Performance-core counterpart | [pcores](Topology_pcores.md) |
| Every logical cpu | [all](Topology_all.md) |
| Shared filtering helper | [indices_of](Topology_indices_of.md) |
| Empty-set display handling | [print_report](print_report.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
