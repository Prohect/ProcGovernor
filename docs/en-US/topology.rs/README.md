# topology module (ProcGovernor)

The `topology` module detects machine CPU topology at startup and exposes it as the v3 cpu-spec built-ins `pcores`, `ecores`, and `all`, plus the `-topology` info mode. It works because Windows exposes two independent views of the processors, and this module joins them: `cpuset_group_and_indices()` (in winapi.rs) turns the `GetSystemCpuSetInformation` flat enumeration into `(processor_group, index_within_group)` pairs, where the position in that vector is the flat logical index that configs and v2 aliases already count in; `GetLogicalProcessorInformationEx(RelationProcessorCore)` describes physical cores as one or more per-group affinity masks carrying each core's SMT sibling set and efficiency class. The module stitches the masks onto the flat index space and labels each physical core P (performance) or E (efficiency).

Why topology is detected at all: v3's portable cpu expressions are computed from it, so a config written once works on any CPU and on the same CPU with Hyper-Threading on or off. The v2 approach required hand-enumerating alias lists per machine and per HT state; deriving `pcores`/`ecores`/`all` from live detection kills that whole maintenance burden and the HT-on/HT-off comment blocks that went with it.

## Enums

| Name | Description |
|------|-------------|
| [CoreClass](CoreClass.md) | Labels a physical core as P (performance) or E (efficiency). |

## Structs

| Name | Description |
|------|-------------|
| [PhysCore](PhysCore.md) | One physical core: SMT sibling logical indices, efficiency class, P/E class, processor group. |
| [Topology](Topology.md) | Machine-wide result: logical cpu count, group count, and the list of physical cores. |
| [RawCore](RawCore.md) | Detection output before the P/E label exists; the raw OS facts of one physical core. |

## Functions

| Name | Description |
|------|-------------|
| [finish](finish.md) | Labels raw cores and packs the final [Topology](Topology.md). |
| [fallback](fallback.md) | Degraded shape when the OS will not describe core relations: one P core per logical cpu. |
| [detect_cores](detect_cores.md) | Parses `RelationProcessorCore` records into raw cores joined onto the flat index space. |
| [print_report](print_report.md) | `-topology` mode output: the core table plus the evaluated built-ins in cpu-spec syntax. |

`finish`, `fallback`, and `detect_cores` are module-internal (not `pub`); `print_report` is the public CLI-facing entry.

## Impl methods on `Topology`

| Name | Description |
|------|-------------|
| [detect](Topology_detect.md) | Entry point: enumerate cpusets, parse core relations, label, or degrade to fallback. Never panics. |
| [pcores](Topology_pcores.md) | Flat logical indices of all P-core physical cores. |
| [ecores](Topology_ecores.md) | Flat logical indices of all E-core physical cores (empty on homogeneous machines). |
| [all](Topology_all.md) | Every flat logical index. |
| [indices_of](Topology_indices_of.md) | Private helper: filter cores by class and flatten their logical indices, sorted. |

## See Also

| Topic | Link |
|-------|------|
| v3 cpu expression parser (consumes the built-ins) | [config3/cpu_expr.rs](../config3/cpu_expr.rs/README.md) |
| Windows CPU set wrappers and flat enumeration | [winapi.rs](../winapi.rs/README.md) |
| `cpuset_group_and_indices` (supplier of the flat index space) | [cpuset_group_and_indices](../winapi.rs/cpuset_group_and_indices.md) |
| CPU index range formatting for the report | [format_cpu_indices](../config.rs/format_cpu_indices.md) |
| v3 design section on topology | [DESIGN_V3.md](../../../DESIGN_V3.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
