# RawCore struct (topology.rs)

Detection output before the P/E label exists: the raw OS facts of one physical core. `RawCore` is an intermediate representation produced by [detect_cores](detect_cores.md) (or [fallback](fallback.md)) and consumed by [finish](finish.md), which assigns the class and packs the final [PhysCore](PhysCore.md).

## Syntax

```rust
struct RawCore {
    logical_indices: Vec<u32>,
    efficiency_class: u8,
    group: u16,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `logical_indices` | `Vec<u32>` | Flat logical indices of this core's SMT siblings, sorted ascending. |
| `efficiency_class` | `u8` | The `EfficiencyClass` value from the `RelationProcessorCore` relation. |
| `group` | `u16` | The processor group this core belongs to. |

## Remarks

- `RawCore` deliberately has no `class` field. The P/E label is a property of the whole machine, not of a single relation, so it is computed centrally in [finish](finish.md) after every core is collected. Splitting detection into a raw stage and a labeling stage is what makes "highest class present = P" and the homogeneous-machine case (all cores one class) correct.
- Moving the raw facts into their own struct also keeps [detect_cores](detect_cores.md)'s responsibility narrow: it only converts OS structures into plain values and never makes a classification decision, which keeps the parsing testable without the labeling policy.
- It is not `pub` because it never escapes the module: the public surface is [Topology](Topology.md) and [PhysCore](PhysCore.md). Code outside the module should not observe an unlabeled core.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Produced by** | [detect_cores](detect_cores.md), [fallback](fallback.md) |
| **Consumed by** | [finish](finish.md) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Labeled result | [PhysCore](PhysCore.md) |
| Producer from OS relations | [detect_cores](detect_cores.md) |
| Producer on degradation | [fallback](fallback.md) |
| Consumer that labels and packs | [finish](finish.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
