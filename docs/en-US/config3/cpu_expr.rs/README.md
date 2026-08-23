# cpu_expr module (ProcGovernor)

The `cpu_expr` module implements v3 CPU expressions (DESIGN_V3.md 2.3): aliases, topology built-ins, ranges, singles, parenthesized lists, hex masks, and left-associative `+`/`-` set algebra. Evaluation is eager: aliases resolve at define time, so every error can name the offending token and carry a line number at load time. This replaces v2's hand-enumerated per-machine alias zoo with topology-derived `pcores`/`ecores`/`all` built-ins that survive CPU upgrades and HyperThreading on/off changes.

## Structs

| Name | Description |
|------|-------------|
| [Builtins](Builtins.md) | The three topology built-ins pre-resolved from the machine, held as plain vectors. |

## Functions

| Name | Description |
|------|-------------|
| [eval](eval.md) | Evaluates a cpu expression to a sorted, deduped list of flat logical indices. |
| [eval_term](eval_term.md) | Evaluates a single term (alias, built-in, hex mask, range, single, or parenthesized list). |
| [parse_list](parse_list.md) | Parses a comma-separated list of singles and inclusive ranges. |

## Builtin methods

| Item | Description |
|------|-------------|
| [Builtins::from_topology](Builtins_from_topology.md) | Builds the built-ins from a detected `Topology`. |
| [Builtins::get](Builtins_get.md) | Looks up a built-in by name. |
| [Builtins::is_builtin_name](Builtins_is_builtin_name.md) | Tests whether a name is a built-in (and therefore reserved). |

## See Also

| Topic | Link |
|-------|------|
| V3 design spec | [DESIGN_V3.md](../../../../DESIGN_V3.md) |
| V3 config DSL | [config3 module](../mod.rs/README.md) |
| Topology detection | [topology.rs](../../topology.rs/README.md) |
| v2 cpu spec parser | [config.rs parse_cpu_spec](../../config.rs/parse_cpu_spec.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
