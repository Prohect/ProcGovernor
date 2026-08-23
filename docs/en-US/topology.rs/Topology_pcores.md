# Topology_pcores method (topology.rs)

Returns the flat logical indices of every P-core physical core. This is the value behind the v3 cpu-spec built-in `pcores`, so a config can say `cpus=pcores` and mean "all the performance cores" without knowing how many there are or which indices they occupy.

## Syntax

```rust
pub fn pcores(&self) -> Vec<u32>
```

## Parameters

None (`&self`).

## Return value

A `Vec<u32>` of flat logical indices belonging to cores whose `class` is [CoreClass::P](CoreClass.md), sorted ascending. On a homogeneous machine this equals [all](Topology_all.md).

## Remarks

- pcores is a thin wrapper over the private [indices_of](Topology_indices_of.md) helper filtered to `CoreClass::P`. Sharing the helper with [ecores](Topology_ecores.md) keeps the two built-ins symmetric: both are "flatten this class's cores, then sort", so their output can be diffed or combined in cpu specs predictably.
- The result is sorted so the emitted cpu-spec string is stable and so `pcores - (0,1)`-style subtraction is unambiguous. Sorting happens after flattening, so it orders the logical indices rather than the cores.
- On a machine with cores present there is always at least one `P` core, because [finish](finish.md) labels the highest efficiency class present as `P`. On the fallback path every logical cpu is its own `P` core, so `pcores == all` there too.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | [print_report](print_report.md), v3 cpu-expr parser (eventually), pool `cpus=pcores` resolution |
| **Callees** | [indices_of](Topology_indices_of.md) |
| **Dependencies** | [CoreClass](CoreClass.md), [PhysCore](PhysCore.md) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Efficiency-core counterpart | [ecores](Topology_ecores.md) |
| Every logical cpu | [all](Topology_all.md) |
| Shared filtering helper | [indices_of](Topology_indices_of.md) |
| Label source | [CoreClass](CoreClass.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
