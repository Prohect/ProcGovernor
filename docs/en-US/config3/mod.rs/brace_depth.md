# brace_depth function (config3/mod.rs)

Returns the current `{`/`}` nesting depth of a string. It is the cheap building block the parser uses to decide whether a group or policy body has closed.

## Syntax

```rust
fn brace_depth(s: &str) -> i32
```

## Parameters

`s: &str`

A candidate statement fragment, with comments already stripped.

## Return value

`i32` - `open - close` over the characters of `s`. Zero means balanced; negative means unbalanced close (more `}` than `{`).

## Remarks

### Why the parser needs it

`parse` uses `brace_depth` to know how many additional physical lines to pull into a group header or a `{}` block. When it returns to zero, the body is complete; while it stays positive, more lines are needed. The depth sign also lets the parser distinguish "still open" from "extra close".

### Not brace-aware for correctness, just for structure

This helper only counts; it does not validate that the braces are well-formed or report where an unmatched brace is. Structural validation (unterminated group, stray `}`) is handled by the caller, which adds the specific `unclosed '{' in group` or `unclosed '}' in policy body` error. This split keeps the helper trivially cheap and the diagnostics precise.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [parse](parse.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Main parser loop | [parse](parse.md) |
| Top-level char finder | [find_top_level](find_top_level.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
