# logical_lines function (config3/mod.rs)

Joins `\`-continued raw lines into logical statements, and folds a line that starts with `;` into the previous logical statement. It remembers each logical line's starting line number so parser errors report the physical line the user should look at.

## Syntax

```rust
fn logical_lines(content: &str) -> Vec<(usize, String)>
```

## Parameters

`content: &str`

The raw config text (which may span multiple physical lines).

## Return value

`Vec<(usize, String)>` - one entry per logical statement, where the first element is the 1-based starting physical line and the second is the trimmed, joined statement text.

## Remarks

### Two continuation mechanisms

- A trailing `\` on a physical line continues the statement onto the next physical line; the backslash is removed and the next line is appended with a single space.
- A physical line whose first non-space character is `;` continues the *previous* logical statement's field list, regardless of whether the previous line ended with `\`. This is the preferred wrapping style (DESIGN_V3.md 2.5) for laying out `prime+=`/`ideal+=` policy blocks each on their own line.

### Why `;`-continuation exists

Without it, a policy block like:

```
game.exe: prio=high; aff=all
        ; prime+={ cpus=pcores }
```

would be three separate statements and the parser would see `: prime+` out of context. Because the second line begins with `;`, it is unambiguous that the user is appending fields to the preceding rule, so this cannot be an accident of formatting.

### Why line numbers matter

Every `(start, text)` keeps the physical line where the statement began. When a statement spans several lines (a group body or a `\`-continued rule), errors are attributed to the start line, which is where the user began typing the construct rather than where it happened to break.

### Trailing continuation

A `\` at the very end of the file simply ends the statement; nothing dangles. The final accumulated entry (if non-empty) is pushed.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [parse](parse.md) |
| Calls | [strip_comment](strip_comment.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Comment handling | [strip_comment](strip_comment.md) |
| Main parser loop | [parse](parse.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
