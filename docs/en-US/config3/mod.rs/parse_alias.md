# parse_alias function (config3/mod.rs)

Parses one `*name = cpu_expr` alias definition, evaluating the expression eagerly against the existing aliases and the built-ins, and stores the resolved flat indices in the `Config`.

## Syntax

```rust
fn parse_alias(text: &str, line_no: usize, cfg: &mut Config, builtins: &Builtins)
```

## Parameters

`text: &str`

The full alias line, e.g. `*pN01 = pcores - (0,1)`.

`line_no: usize`

The 1-based physical line number, used in errors.

`cfg: &mut Config`

Holds the accumulated aliases and the diagnostic buffers.

`builtins: &Builtins`

The machine topology built-ins passed through to `cpu_expr::eval`.

## Return value

None. Diagnostics are pushed onto `cfg.errors` (or `cfg.warnings` for a redefinition).

## Remarks

### Alias names and the built-in collision rule

An alias name must be non-empty and only `[a-z0-9_]` (after lowercasing), so it can be used unambiguously in cpu expressions. Because `pcores`, `ecores`, and `all` are built-ins resolved from topology, an alias with any of those names is rejected as a collision - otherwise a user alias naming a core class would shadow the built-in and confuse every later expression.

### Evaluation is eager

The right-hand side is evaluated once, through `cpu_expr::eval`, against the aliases defined *so far* and the built-ins. This is the design decision that makes aliases portable and error-prone early: a reference to an undefined alias (`*nope`), a bad hex mask, an out-of-range index, or an unparseable token is reported at the alias's own line number, not deferred until a rule uses the alias.

### Redefinition behavior

If an alias name is defined again, the parser emits a warning and the later definition wins (last-wins). This mirrors the duplicate-rule policy: it is not fatal because the user clearly intended to override it, but the warning keeps the shadowing visible.

### Ordering constraint

Aliases are order-sensitive: `*b = *a` must come after `*a = ...`, because evaluation resolves references at define time. This is stricter than v2's lazy resolution but is what makes the eager, line-numbered errors possible.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse](parse.md) |
| Uses | [cpu_expr::eval](../cpu_expr.rs/eval.md), [Builtins](../cpu_expr.rs/Builtins.md) |
| Mutates | [Config](Config.md) `aliases`, `errors`, `warnings` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Main parser | [parse](parse.md) |
| cpu expression evaluator | [../cpu_expr.rs/eval](../cpu_expr.rs/eval.md) |
| Built-in name test | [../cpu_expr.rs/Builtins_is_builtin_name](../cpu_expr.rs/Builtins_is_builtin_name.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
