# strip_comment function (config3/mod.rs)

Removes a `#` comment from one raw config line, returning the text before it.

## Syntax

```rust
fn strip_comment(line: &str) -> &str
```

## Parameters

`line: &str`

A single raw line from the config, possibly containing a `#` comment.

## Return value

`&str` - the portion of `line` before the first `#`.

## Remarks

### Why any `#` is a comment

The v3 language has no quoting, so a `#` can never be part of a value. That makes the first `#` unambiguous as the comment start, independent of an escape mechanism. This is a deliberate simplification: the reserved-character list (DESIGN_V3.md 2.1) declares `#` as "comment to end of line" and keeps the grammar free of quoted strings.

### Interaction with continuation

`strip_comment` runs before continuation joining in `logical_lines`, so a `\` at the end of a line is inspected only after comments are cut. A comment on a continued line therefore ends that line's logical content; the continuation operator must appear before the `#` to be seen.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [logical_lines](logical_lines.md), [is_v3_content](is_v3_content.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Continuation/comment joining | [logical_lines](logical_lines.md) |
| Content detection | [is_v3_content](is_v3_content.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
