# gn_to_flat function (engine3/ideal.rs)

Inverse of [flat_to_gn](flat_to_gn.md): maps a `(processor group, number)` pair back to a flat logical CPU index.

## Syntax

```rust
fn gn_to_flat(group: u16, number: u8) -> Option<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `group` | `u16` | Processor group. |
| `number` | `u8` | Processor number within the group. |

## Return value

`Some(flat)` when the `(group, number)` pair appears in the CPU-set enumeration, otherwise `None`.

## Remarks

### Why this helper is needed

When the OS ideal is read through `get_thread_ideal_processor_ex`, it comes back as a `PROCESSOR_NUMBER` with a group and a number, not a flat index. To decide whether the thread's current ideal already sits inside the rule's flat CPU list (for the lazy in-place claim), the `(group, number)` must be converted back to a flat index so it can be tested against `rule_cpus` and the assigned set with integer equality.

### How it works

It linearly scans `cpuset_group_and_indices()` and returns the position (lifted to `u32`) of the first pair matching both the group and the number. The linear scan is acceptable: the enumeration length is bounded by the number of logical CPUs, which is small in practice.

### `None`

`None` means the `(group, number)` pair does not appear in the enumeration - for example the OS reports an ideal on a CPU not exposed as a CPU set. In that case the caller falls back to assigning the new hint, and the unreadable pair becomes the restore target (a harmless no-op later).

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Caller** | [apply_ideal](apply_ideal.md) |
| **Callees** | `cpuset_group_and_indices` ([winapi](../../winapi.rs/README.md)) |
| **Purity** | Reads the cache of the CPU-set enumeration (already computed at startup). |

## See Also

| Topic | Link |
|-------|------|
| Forward mapping | [flat_to_gn](flat_to_gn.md) |
| Caller | [apply_ideal](apply_ideal.md) |
| CPU-set enumeration | [cpuset_group_and_indices](../../winapi.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
