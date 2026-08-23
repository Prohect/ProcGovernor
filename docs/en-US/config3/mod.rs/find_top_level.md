# find_top_level function (config3/mod.rs)

Finds the byte index of a target character that appears outside any `{}` or `()` nesting. It is used to locate the rule-splitting `:` and the `}`-vs-policy-body probe without being fooled by `:` or `}` inside a body.

## Syntax

```rust
fn find_top_level(s: &str, target: char) -> Option<usize>
```

## Parameters

`s: &str`

The text to scan, with comments already stripped.

`target: char`

The character to locate, e.g. `:`.

## Return value

`Option<usize>` - the byte index of the first top-level `target`, or `None` if there is none.

## Remarks

### Why depth tracking matters

Policy bodies are `{ ... }` and cpu lists are `( ... )`. A `:` inside a `prime+={ cpus=... }` body, or a `}` that closes a body, must not be mistaken for the structural separator the parser is hunting for. `find_top_level` tracks both brace and paren depth and only reports a hit at depth zero.

### Where it is used

`parse_rule` uses it to split `header: fields` at the colon that separates the process names from the fields. `parse` uses it (with `brace_depth`) to detect a rule that has a balanced-but-overhanging construct: a top-level `:` while braces are unbalanced means a policy body ran across lines without `\`, which is a hard error rather than a group header.

### Paren depth and colon

Parens are also tracked because a cpu expression like `(0,1); aff=2` has `;` and `:` outside the parens but commas inside. Although the parser does not currently place a `:` inside parens, tracking both keeps the helper robust if expressions grow.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [parse](parse.md), [parse_rule](parse_rule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Brace counter | [brace_depth](brace_depth.md) |
| Top-level splitter | [split_top_level](split_top_level.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
