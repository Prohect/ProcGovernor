# finish function (topology.rs)

Labels raw cores with their P/E class and packs them into the final [Topology](Topology.md). `finish` is the single place the machine-wide classification decision is made, which is what makes the homogeneous-machine and multi-tier behaviors consistent.

## Syntax

```rust
fn finish(logical_count: u32, entries: &[(u16, u8)], raw: Vec<RawCore>) -> Topology
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `logical_count` | `u32` | Total logical cpus, from the length of the flat enumeration. |
| `entries` | `&[(u16, u8)]` | The flat `(processor_group, index_in_group)` enumeration from `cpuset_group_and_indices`. Used only to derive the group count. |
| `raw` | `Vec<RawCore>` | The unlabeled cores from [detect_cores](detect_cores.md) or [fallback](fallback.md). |

## Return value

A `Topology` with `logical_count`, `groups`, and `cores` (each raw core promoted to a [PhysCore](PhysCore.md) with its class assigned, sorted by first sibling index).

## Remarks

- Classification rule: the highest `efficiency_class` present across all raw cores is `P`, everything below is `E`. This is done here rather than during relation parsing because the label needs the entire machine's data; parsing a single relation cannot know the maximum. The rule collapses a homogeneous machine to all-`P` with an empty `ecores` set, matching the v3 contract that `pcores == all` on non-hybrid CPUs.
- Multi-tier handling: on a chip with three or more efficiency classes, only the top class becomes `P`; all lower classes fold into `E` as one bucket. This keeps the built-in model binary while still selecting only the genuinely fastest cores as `pcores`.
- Sort: `cores` is sorted by `logical_indices.first()` (falling back to `u32::MAX` for an empty sibling list). The OS relation enumeration order is not guaranteed to be stable, so without this sort the core-id column and any downstream index into `cores` would move between runs.
- Group count: `groups` is computed as `max(group id in entries) + 1`, relying on Windows numbering processor groups contiguously from 0. If `entries` is empty it falls back to 0, the only case where no grouping was observed.
- Degenerate input: if `raw` is empty, `max_class` defaults to 0 and the result has no cores but still carries `logical_count` and the group count, so callers never receive a partially-initialized structure.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | [detect](Topology_detect.md), [fallback](fallback.md) |
| **Parameters** | [RawCore](RawCore.md) (input), `&[(u16, u8)]` flat enumeration |
| **Output** | [Topology](Topology.md), [PhysCore](PhysCore.md), [CoreClass](CoreClass.md) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Raw input type | [RawCore](RawCore.md) |
| Labeled output type | [PhysCore](PhysCore.md), [Topology](Topology.md) |
| Classification enum | [CoreClass](CoreClass.md) |
| Degraded producer | [fallback](fallback.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
