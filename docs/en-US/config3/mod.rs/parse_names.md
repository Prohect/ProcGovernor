# parse_names function (config3/mod.rs)

Parses a rule header into either a single lowercased process name or a group's member list. It handles both the `name:` form and the `[label] { a, b, c }:` group form.

## Syntax

```rust
fn parse_names(header: &str, line_no: usize, cfg: &mut Config) -> Option<Vec<String>>
```

## Parameters

`header: &str`

The text before the rule's top-level `:`, e.g. `game.exe` or `tools { pwsh.exe, cmd.exe }`.

`line_no: usize`

The 1-based physical line number, used in errors/warnings.

`cfg: &mut Config`

Carries `groups_count` and the diagnostic buffers.

## Return value

`Option<Vec<String>>` - the lowercased process-name list, or `None` if the header is malformed (in which case an error was pushed).

## Remarks

### Group label is documentation-only

For a group header `label { members }`, the text before `{` is discarded as a documentation label, and the members between the braces become the rule's names. The label is intentionally not stored anywhere; it exists purely so humans can name a rule block. `groups_count` is incremented for each group header.

### Members are comma-or-newline separated

The member text between braces is split on `,` and each part trimmed and lowercased. Because the main parser already collapsed newlines into a comma-joined body (see [parse](parse.md)), this single split handles both `{ a, b }` and a multi-line group. Empty members are filtered out.

### An empty group is a warning, not an error

A group with no members produces a `group has no members` warning and `None`. The rule is dropped, but the config is still valid - an empty group is more likely a leftover than a hard failure, and v3 chooses to keep it recoverable.

### Dangling token after `}`

A header like `{ a } x:` (text after the closing brace) is an error: the parser cannot tell whether `x` is a stray label or a mis-typed member. This strictness prevents silently dropping the trailing word.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_rule](parse_rule.md) |
| Mutates | [Config](Config.md) `groups_count`, `errors`, `warnings` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Rule parser | [parse_rule](parse_rule.md) |
| Result type | [Config](Config.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
