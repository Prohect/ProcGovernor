# Topology_detect method (topology.rs)

Entry point for machine topology detection. Enumerates the CPU set space, parses physical-core relations, assigns the P/E labels, and returns a fully-formed [Topology](Topology.md). It never panics and never fails: any detection problem degrades to the per-logical fallback so the v3 built-ins are always well-defined.

## Syntax

```rust
pub fn detect() -> Topology
```

## Parameters

None.

## Return value

A [Topology](Topology.md) with a valid `logical_count`, `groups`, and `cores`. The value is always usable: at worst it reflects the one-core-per-logical fallback.

## Remarks

The control flow deliberately resolves to a usable [Topology](Topology.md) at every step rather than propagating errors, because callers (the `-topology` report, and eventually the v3 cpu-expr parser) must never observe an undefined built-in.

1. Call [cpuset_group_and_indices](../winapi.rs/cpuset_group_and_indices.md) to get the flat `(group, index_in_group)` enumeration. Its length is `logical_count`.
2. If the enumeration is empty there is no index space to join core masks onto, so size the machine from `std::thread::available_parallelism()` (defaulting to 0) and return [fallback](fallback.md). This keeps the report displayable even when `GetSystemCpuSetInformation` yields nothing.
3. Otherwise parse core relations with [detect_cores](detect_cores.md). If that returns `None` (the API call failed) or an empty set, the OS did not give usable relation information, so return [fallback](fallback.md).
4. Otherwise hand the raw cores to [finish](finish.md), which assigns classes, sorts the cores, and computes the group count.

Why `available_parallelism` rather than a hardcoded count on the empty path: it is the only process-independent fallback that reflects how many cpus exist, and `map_or(0)` keeps the value from ever failing. It is a degraded source (it can respect the process affinity mask), used only when the flat enumeration is unavailable.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | [print_report](print_report.md), and downstream v3 config code that needs the built-ins |
| **Callees** | [cpuset_group_and_indices](../winapi.rs/cpuset_group_and_indices.md), [detect_cores](detect_cores.md), [finish](finish.md), [fallback](fallback.md), `std::thread::available_parallelism` |
| **Win32 API** | `GetSystemCpuSetInformation` (via `cpuset_group_and_indices`); `GetLogicalProcessorInformationEx(RelationProcessorCore)` (via [detect_cores](detect_cores.md)) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Result type | [Topology](Topology.md) |
| Core parsing | [detect_cores](detect_cores.md) |
| Class assignment and packing | [finish](finish.md) |
| Degraded path | [fallback](fallback.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
