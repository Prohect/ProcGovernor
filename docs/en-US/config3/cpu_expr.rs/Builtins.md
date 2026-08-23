# Builtins struct (cpu_expr.rs)

The three topology built-ins, pre-resolved from the machine: `pcores`, `ecores`, and `all`. They are kept as plain `Vec<u32>` (not a borrowed `&Topology`) so unit tests can fabricate machines without touching Windows APIs.

## Syntax

```rust
pub struct Builtins {
    pub pcores: Vec<u32>,
    pub ecores: Vec<u32>,
    pub all: Vec<u32>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `pcores` | `Vec<u32>` | Flat logical indices of all P-core physical cores. |
| `ecores` | `Vec<u32>` | Flat logical indices of all E-core physical cores. Empty on a homogeneous machine. |
| `all` | `Vec<u32>>` | Every logical cpu on the machine, in enumeration order. |

## Remarks

### Why flat indices, not masks

The v3 cpu model uses flat logical indices throughout, consistent with the existing cpu-set code (the `GetSystemCpuSetInformation` enumeration order). This makes built-in values directly usable in cpu expressions and keeps pools/ideals group-agnostic - the hex-bitmask cap of 64 cpus does not apply. This is a deliberate break from v2, which hand-enumerated aliases per machine and per HyperThreading state.

### Why plain vectors rather than a live Topology reference

Holding the resolved values (not the topology object) decouples parsing from the live machine. Tests can construct a `Builtins` directly, and a config parsed on one topology document can be checked against another. The resolution happens once at startup via `from_topology`.

### Built-in names are reserved

`pcores`, `ecores`, and `all` are reserved words in cpu expressions: `parse_alias` rejects an alias with any of these names, and `eval_term` resolves them before any alias lookup. This prevents a user alias from shadowing a core class.

### Homogeneous machines

Per DESIGN_V3.md section 5, the efficiency-class heuristic assigns the highest class present as P-cores and everything below as E-cores. A machine with only one class therefore has `ecores` empty and `all` equal to `pcores`; a machine with no E-cores simply has an empty `ecores` built-in, which any cpu expression resolves to an empty set.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Created by | [from_topology](Builtins_from_topology.md) |
| Used by | [eval](eval.md), [eval_term](eval_term.md), config3 [parse_alias](../mod.rs/parse_alias.md) |
| Backing source | `Topology` (see [topology.rs](../../topology.rs/README.md)) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Factory | [from_topology](Builtins_from_topology.md) |
| Lookup | [get](Builtins_get.md) |
| Reserved-name test | [is_builtin_name](Builtins_is_builtin_name.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
