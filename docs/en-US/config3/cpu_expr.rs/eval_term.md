# eval_term function (cpu_expr.rs)

Evaluates a single term of a cpu expression into a sorted index list. It is the term-level dispatcher: parenthesized list, alias reference, built-in, hex mask, or a plain single/range/comma list.

## Syntax

```rust
fn eval_term(term: &str, aliases: &HashMap<String, Vec<u32>>, builtins: &Builtins) -> Result<Vec<u32>, String>
```

## Parameters

`term: &str`

One trimmed term, e.g. `(0,1,4-6)`, `*p`, `pcores`, `0xFF`, `5`, or `0-7`.

`aliases: &HashMap<String, Vec<u32>>`

Previously defined aliases.

`builtins: &Builtins`

The topology built-ins.

## Return value

`Result<Vec<u32>, String>` - the resolved index list, or an error naming the term.

## Remarks

### Dispatch order

1. If the term is parenthesized (`(`...`)`), recurse into `parse_list(inner)`. An unbalanced close is reported.
2. If the term ends with `)` without starting with `(`, it is an unbalanced `)`.
3. If the term is `*name`, look up the alias. An empty `*` or an undefined alias is an error naming the alias.
4. If the term (lowercased) matches a built-in name, return that list.
5. If the term starts with `0x`/`0X`, parse a legacy hex mask. 1-16 hex digits are expected; fewer or more is an error. Bits are expanded into indices `0..64`.
6. Otherwise, `parse_list(term, term)` handles a single index, a range, or a comma list.

### Why alias references use `*`

The `*` prefix makes alias references unambiguous against numeric literals, so `*p` can be distinguished from `5`. Alias names must be `[a-z0-9_]` (enforced at define time), so `*p` can never be confused with a hex mask or a range.

### Hex mask cap

The hex mask path decodes a `u64`, so it can only express up to 64 cpus (bit 63). This is the documented legacy limit; on machines over 64 logical cpus, use ranges, `pcores`/`ecores`/`all`, or an alias. A hex mask value that sets a bit beyond the machine's logical cpu count is caught later by `eval`'s final-fold bounds check.

### Empty alias reference

`*` with no name is rejected as `empty alias reference '*'`, keeping the strict-parse guarantee. Term-level errors are bare; `eval` (or the caller) attaches context.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [eval](eval.md) |
| Uses | [parse_list](parse_list.md), [Builtins::get](Builtins_get.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Top-level evaluator | [eval](eval.md) |
| List/range parsing | [parse_list](parse_list.md) |
| Built-in lookup | [Builtins_get](Builtins_get.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
