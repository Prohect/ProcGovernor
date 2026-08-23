# detect_cores function (topology.rs)

Parses `GetLogicalProcessorInformationEx(RelationProcessorCore)` records into unlabeled [RawCore](RawCore.md) values, joining each physical core's per-group affinity mask onto the flat logical index space. Returns `None` when the API itself fails.

## Syntax

```rust
fn detect_cores(entries: &[(u16, u8)]) -> Option<Vec<RawCore>>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `entries` | `&[(u16, u8)]` | The flat `(processor_group, index_in_group)` enumeration from `cpuset_group_and_indices`. Its order defines the flat index space and its tuples are the join keys. |

## Return value

`Some(Vec<RawCore>)` when relation parsing succeeds (possibly empty if no core masks resolve), or `None` when `GetLogicalProcessorInformationEx` reports failure or requires no buffer.

## Remarks

- Join key rationale: the config-facing identity of a logical cpu is its flat index (position in the `GetSystemCpuSetInformation` enumeration). A `GROUP_AFFINITY` mask only names processors by `(group, bit)`, so the flat index cannot be derived from a mask alone on a multi-group machine. `detect_cores` builds a map `(group, index_in_group) -> flat index` and uses it to translate each mask bit to a flat logical index. This is what makes the built-ins correct on machines with more than 64 logical cpus, which v2 hardcoded to group 0 and broke.
- Two-call pattern: the first call passes `None` and is expected to return `ERROR_INSUFFICIENT_BUFFER`, populating `required` with the needed byte count. The return is ignored because only the size matters. If `required == 0` the API gave no relation data, so `None` is returned. The second call fills the buffer and uses `.ok()?` to propagate failure as `None`.
- Buffer walk: records are variable-length, so the code advances by each entry's `Size` field (breaking on a `Size` of 0 as a safety guard) and skips any record whose `Relationship` is not `RelationProcessorCore`.
- Core-to-mask rule: each `GROUP_AFFINITY` mask becomes one core. A physical core never spans processor groups (on the architectures Windows exposes), so `GroupCount` masks each represent a core carrying that mask's group. It reads `EfficiencyClass` from the same relation so every derived core knows its tier.
- Bit translation: for each set bit in the mask, it looks up `(mask.Group, bit)` in the map; if the pair is absent the bit is dropped. Sibling lists that end up empty are skipped, so a mask that references cpus not present in the flat enumeration does not produce a broken core. The surviving sibling list is sorted, establishing the invariant that [finish](finish.md) relies on for its stable core ordering.
- Why `Option` rather than an empty `Vec` on failure: `None` means "the OS did not give us relation data", which must route to [fallback](fallback.md); an empty `Vec` would mean "there are no cores", which is also handled by the fallback but for a different reason. Returning `None` keeps the two distinguishable at the [detect](Topology_detect.md) call site.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Called by** | [detect](Topology_detect.md) |
| **Callees** | [cpuset_group_and_indices](../winapi.rs/cpuset_group_and_indices.md) (only transitively at the caller), `GetLogicalProcessorInformationEx` |
| **Output** | [RawCore](RawCore.md) |
| **Win32 API** | `GetLogicalProcessorInformationEx(RelationProcessorCore)` |
| **Windows structs** | `SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`, `GROUP_AFFINITY` |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Caller that routes failure to fallback | [detect](Topology_detect.md) |
| Output type | [RawCore](RawCore.md) |
| Consumer that labels the cores | [finish](finish.md) |
| Flat index space supplier | [cpuset_group_and_indices](../winapi.rs/cpuset_group_and_indices.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
