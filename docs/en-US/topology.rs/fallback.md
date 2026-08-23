# fallback function (topology.rs)

Degraded shape used when the OS will not describe core relations: one synthetic P core per logical cpu. `fallback` is what keeps the v3 built-ins well-defined on machines or API paths where `GetLogicalProcessorInformationEx` fails or returns nothing usable.

## Syntax

```rust
fn fallback(logical_count: u32, entries: &[(u16, u8)]) -> Topology
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `logical_count` | `u32` | Total logical cpus to manufacture a core for. |
| `entries` | `&[(u16, u8)]` | Flat `(processor_group, index_in_group)` enumeration, used to assign each synthetic core its group; may be empty. |

## Return value

A `Topology` where every logical cpu `0..logical_count` is its own P core, `ecores` is empty, and `groups` is derived from `entries`.

## Remarks

- Why one P core per logical cpu: it makes `all == pcores` and leaves `ecores` empty, so configs written against the built-ins (for example `cpus=pcores` or `aff=all`) keep behaving sanely when real core relations are unavailable. Treating each logical as its own physical core is the conservative assumption that changes nothing about which cpus are addressable.
- Each synthetic core reports `efficiency_class = 0`. Because every core shares that single value, [finish](finish.md) labels them all `P` - exactly the homogeneous-machine outcome.
- Each synthetic core records its group from `entries.get(i)` (or 0 when `entries` is empty), so even the degraded path is group-aware for multi-group machines with more than 64 logical cpus.
- A log line is emitted so operators can see that the reported `pcores`/`ecores` are approximations rather than a real detection.
- Edge case: on the empty-enumeration path [detect](Topology_detect.md) calls `fallback(n, &[])` with `n` from `available_parallelism`. In that case `entries` is empty, so `groups` computes to 0 even though `logical_count` may be nonzero; no grouping was ever observed, so 0 is the only honest value.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Called by** | [detect](Topology_detect.md) when the flat enumeration is empty or [detect_cores](detect_cores.md) fails |
| **Callees** | [finish](finish.md) |
| **Parameters** | `logical_count`, `&[(u16, u8)]` flat enumeration |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Entry point that degrades here | [detect](Topology_detect.md) |
| Classifier it feeds | [finish](finish.md) |
| Real parsing path | [detect_cores](detect_cores.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
