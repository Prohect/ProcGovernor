# parse_field function (config3/mod.rs)

Parses a single field of a rule and writes it into the `Rule`. A field is either a `key=value` pair or a policy add (`prime+={ ... }` / `ideal+={ ... }`).

## Syntax

```rust
fn parse_field(field: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins)
```

## Parameters

`field: &str`

One trimmed field, e.g. `prio=high`, `aff=all`, or `prime+={ cpus=pcores }`.

`line_no: usize`

The 1-based physical line number, used in diagnostics.

`rule: &mut Rule`

The rule being populated.

`cfg: &mut Config`

Shared `aliases` map and diagnostics.

`builtins: &Builtins`

Passed through to cpu expression evaluation.

## Return value

None. Errors/warnings go to `cfg`.

## Remarks

### Two field shapes

- **key=value** (process-level): `prio`, `job`, `aff`, `set`, `reset_ideal`, `io`, `mem`, `every`, `track`.
- **policy add** (thread-level, repeatable): `prime+={ ... }` and `ideal+={ ... }`, whose literal names are detected case-insensitively (`lower.starts_with`).

Each policy add requires a `{ ... }` body; a missing body is an error. The body is then delegated to [parse_pool](parse_pool.md) or [parse_ideal](parse_ideal.md).

### The generic duplicate-key guard

A `set_once!` macro is used for every single-valued key. If the slot is already `Some`, it pushes a `duplicate key '<key>'` error instead of silently overwriting. This is the strictness guarantee: repeated keys are almost always paste errors, and v2's silent last-wins hid them. `every` and `reset_ideal` are not guarded - `every` genuinely defaults and re-set is harmless (and clamped), while `reset_ideal` is a simple bool not subject to paste ambiguity; every other key is guarded.

### The priority/CPU/bool/value dispatch

| Key | Handling |
|-----|----------|
| `prio` | `parse_prio(..., ProcessPriority::from_str, None)`. |
| `job`/`aff`/`set` | `cpu_expr::eval`, stored as `Option<Vec<u32>>`. |
| `reset_ideal` | bool literal `true`/`false`. |
| `io`/`mem` | `parse_prio(..., IOPriority/MemoryPriority::from_str, None)`. |
| `every` | `u32`, with `0` clamped to `1` (warning). |
| `track` | `u32`. |
| anything else | `unknown key '<key>'` error. |

The `every=0` clamp is the one lenience here: `every=0` would mean "never apply", which is a nonsense setting, but the fix (treating it as `1`) is unambiguous and keeps the config valid.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_rule](parse_rule.md) |
| Uses | [cpu_expr::eval](../cpu_expr.rs/eval.md), [parse_prio](parse_prio.md), [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |
| Mutates | [Rule](Rule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Rule parser | [parse_rule](parse_rule.md) |
| Strict priority parsing | [parse_prio](parse_prio.md) |
| Pool builder | [parse_pool](parse_pool.md) |
| Ideal-rule builder | [parse_ideal](parse_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
