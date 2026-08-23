# Topology_indices_of method (topology.rs)

Private helper that collects the flat logical indices of all physical cores of one class, sorted. It is the single implementation behind both [pcores](Topology_pcores.md) and [ecores](Topology_ecores.md).

## Syntax

```rust
fn indices_of(&self, class: CoreClass) -> Vec<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `class` | [CoreClass](CoreClass.md) | Which class of cores to collect (`P` or `E`). |

## Return value

A `Vec<u32>` of flat logical indices belonging to cores whose `class` equals `class`, sorted ascending. Empty when no core of that class exists (for example `ecores` on a homogeneous machine).

## Remarks

- The method is private because the public built-ins `pcores` and `ecores` are the intended interface; exposing a raw "give me class X" would leak the classification model to callers and invite confusion between the derived `class` and the raw `efficiency_class`.
- It filters `self.cores` by `c.class == class`, flattens each matching core's `logical_indices`, then sorts. Sorting after flattening orders the resulting logical indices, not the cores, which is what cpu-spec output needs.
- Sorting is not cosmetic: it makes the emitted cpu-string deterministic and makes set math like `pcores - (0,1)` well-defined. The per-core sibling vectors are already sorted by [detect_cores](detect_cores.md), but collected across cores the concatenation is not globally ordered, so an explicit sort is required.
- Because this is called by both `pcores` and `ecores`, P and E selections are guaranteed to use identical logic; the only difference is the class argument, which keeps the two built-ins symmetric.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Called by** | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md) |
| **Dependencies** | [CoreClass](CoreClass.md), [PhysCore](PhysCore.md) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Public P selector | [pcores](Topology_pcores.md) |
| Public E selector | [ecores](Topology_ecores.md) |
| Filter predicate | [CoreClass](CoreClass.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
