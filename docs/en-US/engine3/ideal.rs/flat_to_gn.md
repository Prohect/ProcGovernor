# flat_to_gn function (engine3/ideal.rs)

Maps a flat logical CPU index to its `(processor group, number)` pair via the CPU-set enumeration.

## Syntax

```rust
fn flat_to_gn(flat: u32) -> Option<(u16, u8)>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `flat` | `u32` | A flat logical CPU index. |

## Return value

`Some((group, number))` when `flat` is a valid index into the CPU-set enumeration, otherwise `None`.

## Remarks

### Why this helper is needed

`SetThreadIdealProcessorEx` requires a `PROCESSOR_NUMBER` with an explicit group and number, whereas the rest of the v3 engine works in a flat logical index space. `cpuset_group_and_indices()` returns the `(group, logical_processor_index)` pair for every flat index, in enumeration order, so this helper simply indexes into that vector. Because the flat index is the same index space every other v3 component uses, the rule's CPU aliases work without any remapping on the caller's side.

### The v2 bug-4 fix

v2 hardcoded processor group 0 when setting ideal processors, which steered every thread to group 0 on multi-processor-group systems. This lookup resolves the true group per flat index, so hints land on the correct group. The associated inverse, [gn_to_flat](gn_to_flat.md), handles the reverse direction when reading an OS ideal back and comparing it to flat rule CPUs.

### `None`

`None` means the flat index is out of range of the enumeration, which should not happen for a valid rule CPU but is a cheap guard against stale or hand-built inputs.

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
| Inverse mapping | [gn_to_flat](gn_to_flat.md) |
| Caller | [apply_ideal](apply_ideal.md) |
| CPU-set enumeration | [cpuset_group_and_indices](../../winapi.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
