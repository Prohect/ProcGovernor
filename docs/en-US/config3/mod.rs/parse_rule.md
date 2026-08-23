# parse_rule function (config3/mod.rs)

Parses one logical rule line into a `Rule`. It splits the header (process names) from the field list, then feeds each `;`-separated field to `parse_field`.

## Syntax

```rust
fn parse_rule(text: &str, line_no: usize, cfg: &mut Config, builtins: &Builtins) -> Option<Rule>
```

## Parameters

`text: &str`

The full logical rule line, e.g. `game.exe: prio=high; aff=all; prime+={ ... }`.

`line_no: usize`

The 1-based physical line number, used in errors and warnings.

`cfg: &mut Config`

Shared diagnostics and the `aliases` map used to resolve cpu expressions.

`builtins: &Builtins`

Passed through to `cpu_expr::eval` for the cpu fields.

## Return value

`Option<Rule>` - `Some(rule)` when the header parsed and at least one field was accepted; `None` when the header is malformed (no top-level `:`), in which case an error was pushed.

## Remarks

### Splitting the header from the fields

`find_top_level` locates the first `:` outside braces/parens. The header (before it) goes to `parse_names`; the remainder is split on top-level `;` and each part goes to `parse_field`. Using `find_top_level` rather than `split_once(':')` matters because a `:` inside a policy-body value must not be treated as the header separator.

### Identical pool cpu sets: the copy-paste smell

After the fields are parsed, `parse_rule` compares every pair of the rule's resolved pool cpu sets. Two pools whose `cpus` resolve to the *identical* set trigger a warning, because that is very likely a copy-paste accident with no possible use. Overlapping-but-not-identical sets are the intended carve-out pattern (DESIGN_V3.md 3.2) and do NOT warn - this is the rescoped design 3.2 behavior, distinct from v2's blanket overlap warning.

### A rule with no settings

`parse_rule` calls `Rule::has_no_settings` and warns if every field is at its default. Such a rule is valid but almost certainly incomplete - v3 warns rather than errors because a name-only rule is still allowed to be a no-op placeholder.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse](parse.md) |
| Uses | [parse_names](parse_names.md), [parse_field](parse_field.md), [find_top_level](find_top_level.md), [split_top_level](split_top_level.md) |
| Returns | [Rule](Rule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Main parser | [parse](parse.md) |
| Name parser | [parse_names](parse_names.md) |
| Field parser | [parse_field](parse_field.md) |
| Rule type | [Rule](Rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
