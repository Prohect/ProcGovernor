# CoreClass enum (topology.rs)

Classifies a physical core as a performance core (`P`) or an efficiency core (`E`). A core's class is not an intrinsic OS property a single relation carries; it is a machine-derived property. The highest efficiency class present anywhere on the machine defines `P`, and every core below that `P` tier folds into `E`. That is why the label is not assigned while parsing relations but centrally in [finish](finish.md).

## Syntax

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreClass {
    P,
    E,
}
```

## Variants

| Variant | Description |
|---------|-------------|
| `P` | A performance core: its `efficiency_class` equals the machine-wide maximum. |
| `E` | An efficiency core: its `efficiency_class` is below the machine-wide maximum. |

## Return value

None. `CoreClass` is a value type used only as a field in [PhysCore](PhysCore.md).

## Remarks

- The class is assigned in one place, [finish](finish.md), after all raw cores are collected. This matters because on a homogeneous machine every core reports the same efficiency class; labeling each core independently during relation parsing would not be able to know whether that shared value is "the" performance tier or just the only tier. Central assignment lets the single machine-wide rule "highest present = P" collapse a homogeneous machine to all-`P` with an empty `ecores` set, which is exactly the v3 contract: `pcores == all` and `ecores` empty.
- Only the top tier is `P`. On a hypothetical chip with three or more efficiency classes, the middle tier is not `P`; every non-maximum tier folds into `E`. This keeps the built-in model binary (P/E) while still being correct about which cores are the fastest.
- `Copy` is derived so a `CoreClass` can be stored repeatedly and cheaply inside the per-core [PhysCore](PhysCore.md). `PartialEq`/`Eq` let [indices_of](Topology_indices_of.md) filter cores with `c.class == class`.
- The mapping from the OS efficiency class value to a P/E label matches the convention verified on live hybrid hardware in DESIGN_V3.md section 5: the highest numerical `EfficiencyClass` is the performance tier. Documentation of the lower-level value is on the raw [PhysCore](PhysCore.md) field.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Produced by** | [finish](finish.md) |
| **Stored in** | [PhysCore](PhysCore.md)`.class` |
| **Consumed by** | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [indices_of](Topology_indices_of.md), [print_report](print_report.md) |
| **Win32 API** | None (the class is computed, not read directly) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Core that carries the class | [PhysCore](PhysCore.md) |
| Where the label is assigned | [finish](finish.md) |
| Built-in selectors using the class | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
