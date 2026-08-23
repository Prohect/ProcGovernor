# Topology_all method (topology.rs)

Returns every flat logical index in the machine. This is the value behind the v3 cpu-spec built-in `all`, the catch-all that means "every logical cpu" regardless of the P/E split or how detection succeeded.

## Syntax

```rust
pub fn all(&self) -> Vec<u32>
```

## Parameters

None (`&self`).

## Return value

A `Vec<u32>` of every index in `0..logical_count`, in ascending order by construction.

## Remarks

- `all` is intentionally computed from the stored `logical_count` and not from `cores`. The built-in's meaning is "all logical processors that exist", independent of whether the OS described physical-core relations. Deriving it from `cores` would shrink `all` whenever a relation was missed or when the fallback produced a different core count.
- The values are already sorted because the range `0..logical_count` is generated in order; no sort is needed. This is why the built-in can be used directly in expressions such as `all - (20,21)`.
- `all` is identical to `pcores` on a homogeneous or fallback machine, and to `pcores + ecores` on a hybrid machine. It is kept as a separate built-in so a config can express "everything" without reasoning about which cores are which class.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | [print_report](print_report.md), v3 cpu-expr parser (eventually), config rules writing `aff=all` |
| **Callees** | None (reads `logical_count`) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Performance-core selector | [pcores](Topology_pcores.md) |
| Efficiency-core selector | [ecores](Topology_ecores.md) |
| Field it reads | [Topology](Topology.md)`.logical_count` |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
