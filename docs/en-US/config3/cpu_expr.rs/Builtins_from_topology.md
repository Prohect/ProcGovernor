# Builtins::from_topology method (cpu_expr.rs)

Builds a `Builtins` snapshot from a detected machine topology. It is the single place the raw topology is folded into the three core-class lists parsed configs depend on.

## Syntax

```rust
pub fn from_topology(t: &Topology) -> Self
```

## Parameters

`t: &Topology`

The detected topology. Must expose `pcores()`, `ecores()`, and `all()` as flat logical-index slices.

## Return value

`Self` - a `Builtins` holding `pcores`, `ecores`, and `all` cloned from the topology.

## Remarks

### Why clone here

The `Builtins` deliberately owns `Vec<u32>` rather than borrowing the topology. Ownership means the snapshot is independent of the topology's lifetime and can be passed around freely; `Topology` is a startup-only object. Cloning three index lists is cheap and happens once.

### Determinism

The resulting lists come straight from the topology's accessors, so they share the same flat-index enumeration order used everywhere else (the `GetSystemCpuSetInformation` order). This is what keeps a built-in literal directly usable in a cpu spec with no extra translation.

### When it is called

`validate_file` and `migrate` call this against `Topology::detect()` so parse/migrate validation is against the real machine. Unit tests instead construct `Builtins` directly, which is exactly why the struct stores vectors rather than the topology.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [validate_file](../mod.rs/validate_file.md), [migrate](../migrate.rs/migrate.md) |
| Depends on | [Topology](../../topology.rs/README.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Owning struct | [Builtins](Builtins.md) |
| Lookup | [get](Builtins_get.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
