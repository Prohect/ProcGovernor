# parse_list function (cpu_expr.rs)

Parses a comma-separated list of singles and inclusive ranges into a flat index list. It is the lowest-level cpu-spec parser, used both for whole expressions and for the inside of a parenthesized list.

## Syntax

```rust
fn parse_list(inner: &str, orig: &str) -> Result<Vec<u32>, String>
```

## Parameters

`inner: &str`

The comma-separated items, e.g. `0,1,4-6` or `5`.

`orig: &str`

The original expression fragment, used to name the source in error messages (for example the enclosing term or the full expression).

## Return value

`Result<Vec<u32>, String>` - the parsed indexes (not sorted/deduped at this level; `eval` sorts and dedups after folding), or an error.

## Remarks

### Item formats

Each comma-separated item is either:

- a single index (`5`) parsed as `u32`; or
- an inclusive range (`0-7`), where both ends parse as `u32` and `start <= end` is required.

An empty item (`0,,1`) is an error. A range with `start > end` (e.g. `5-3`) is an error, because the reverse range is almost certainly a typo and a strict parser should not guess.

### Where it runs

`eval_term` calls it for the bare (non-parenthesized) fallback and recurses into it for a parenthesized list. When reached for the whole expression it is the alias-style single list; when reached for a term it handles the list-without-parentheses case that `eval` already validated.

### Error context

The `orig` argument is the term or expression the item came from, so `unparseable cpu index 'x' in '(0,x)'` names both the bad token and its enclosing list. This is part of the "errors name the token" design: the user never has to guess which expression was malformed.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [eval_term](eval_term.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Term dispatcher | [eval_term](eval_term.md) |
| Top-level evaluator | [eval](eval.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
