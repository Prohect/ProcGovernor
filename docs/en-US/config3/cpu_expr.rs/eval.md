# eval function (cpu_expr.rs)

Evaluates a v3 cpu expression to a sorted, deduped list of flat logical indices. It is the top-level entry point used by alias definitions and every cpu-valued rule/pool key.

## Syntax

```rust
pub fn eval(expr: &str, aliases: &HashMap<String, Vec<u32>>, builtins: &Builtins) -> Result<Vec<u32>, String>
```

## Parameters

`expr: &str`

The expression string, e.g. `pcores - (0,1)`, `*p + (8,9)`, `0-7`, or `0xFF`.

`aliases: &HashMap<String, Vec<u32>>`

Previously defined aliases, resolved to flat indices at define time.

`builtins: &Builtins`

The `pcores`/`ecores`/`all` topology built-ins.

## Return value

`Result<Vec<u32>, String>`:

- `Ok(cpus)` - a sorted, deduplicated list of flat logical indices.
- `Err(msg)` - a bare message; the caller prepends line numbers and/or key context.

## Remarks

### The grammar

`eval` splits the expression into `(subtract?, term)` pairs at paren-depth 0, on `+` and `-`. Terms are then combined left-associatively as set union (`+`) or set difference (`-`). `has_ops` is set when more than one term exists, which triggers the parenthesized-list rule.

### `-` range-vs-subtraction disambiguation

A `-` is treated as a range dash only when a digit sits immediately on both sides (`0-7`); otherwise it is subtraction (`pcores - 5`). This is what makes `0-7` parse as a range while `pcores - (0,1)` parses as subtraction. The disambiguation rule (DESIGN_V3.md 2.3) is baked into the scanning pass, so range syntax and subtraction never fight.

### The parenthesized-list rule under `+`/`-`

Bare comma lists (e.g. `0,1,4`) are legal only when they are the whole expression. Under `+`/`-` algebra they must be parenthesized (`(0,1,4)`) because a comma at depth 0 would otherwise mix list items with set operators at one level. A violation is a hard error, never a silent reinterpretation.

### Final-fold index bounds check

After folding, the largest index is compared against `builtins.all.len()`. An index at or beyond the machine's logical cpu count is a hard error (`cpu index N out of range`). The check is on the final folded set, not per-term, so `all - (20,21)` is legal (the folded set stays in range) while `25` alone is not. This is the "typos should not be silent" guarantee: built-ins exist so configs need no machine-specific magic numbers.

### Hex masks and `;`

A `;` in an expression is rejected with guidance to use `,` and parentheses, because `;` is the v3 field separator and has no place inside a cpu value. Hex masks (`0xFF`) remain valid and are expanded to the bits set in a `u64` (so naturally capped at 64 cpus, a documented legacy limit).

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [parse_alias](../mod.rs/parse_alias.md), [parse_field](../mod.rs/parse_field.md), [parse_policy_kv](../mod.rs/parse_policy_kv.md) |
| Uses | [eval_term](eval_term.md), [parse_list](parse_list.md), [Builtins](Builtins.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Single-term evaluation | [eval_term](eval_term.md) |
| List/range parsing | [parse_list](parse_list.md) |
| Built-ins | [Builtins](Builtins.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
