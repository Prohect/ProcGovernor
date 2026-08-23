# Topology struct (topology.rs)

The machine-wide result of topology detection: how many logical cpus exist, how many processor groups hold them, and the ordered list of physical cores. This struct is what the v3 cpu-spec built-ins are computed from, so it must be well-defined even when the OS refuses to describe core relations - which is why it always holds a meaningful value produced by [detect](Topology_detect.md).

## Syntax

```rust
#[derive(Clone, Debug)]
pub struct Topology {
    pub logical_count: u32,
    pub groups: u16,
    pub cores: Vec<PhysCore>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `logical_count` | `u32` | Total number of logical cpus in the flat index space (the length of the `GetSystemCpuSetInformation` enumeration). |
| `groups` | `u16` | Number of processor groups. Windows numbers groups contiguously from 0, so this is the maximum group id plus one. |
| `cores` | `Vec<PhysCore>` | The physical cores, sorted by their first logical index so the ordering is stable across runs. |

## Remarks

- `logical_count` is kept as a top-level field, not derived from `cores`, because the built-in `all` must equal every logical cpu regardless of how detection succeeded. In the [fallback](fallback.md) path each logical cpu is its own core, so `cores.len()` would equal `logical_count`; in the [finish](finish.md) path a missed relation could make them differ. Keeping the enumeration length separately makes `all` correct and independent of classification quality.
- `groups` is stored so the built-ins and the `-topology` report can describe machines larger than 64 logical cpus. Windows assigns group ids sequentially starting at 0, so `max group id + 1` is a reliable count; a single-group machine reports 1. In the fallback with an empty enumeration this can collapse to 0, which is the only case where no grouping was ever observed.
- `cores` is explicitly sorted by first sibling index in [finish](finish.md). The relation enumeration order is not contractual, so without the sort the core-id column in `-topology` (and any downstream consumer indexing `cores`) would be unstable across runs and reboots. Sorting makes the core ids deterministic.
- The struct is a plain data carrier with no invariants beyond those established at build time; `Clone`/`Debug` are derived for aggregation and reporting.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Produced by** | [detect](Topology_detect.md) (via [finish](finish.md) or [fallback](fallback.md)) |
| **Dependencies** | [PhysCore](PhysCore.md) |
| **Consumed by** | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [all](Topology_all.md), [indices_of](Topology_indices_of.md), [print_report](print_report.md), and downstream v3 cpu-expr/pool code |
| **Win32 API** | None (data container) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Entry point that builds it | [detect](Topology_detect.md) |
| Core element | [PhysCore](PhysCore.md) |
| Built-in selectors | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [all](Topology_all.md) |
| Where the label and ordering are set | [finish](finish.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
