# is_v3_content function (config3/mod.rs)

Detects whether a config string is v3 by testing its first non-comment statement for `@version = 3`. That directive is what selects the v3 parser over the v2 one.

## Syntax

```rust
pub fn is_v3_content(content: &str) -> bool
```

## Parameters

`content: &str`

The raw config text.

## Return value

`bool` - `true` when the first non-comment, non-empty line is `@version = 3` (case-insensitive on the directive name and value number), otherwise `false`.

## Remarks

### Detection is deliberately first-statement-only

The scanner walks lines in order, skips blank lines and fully commented lines, then inspects the first surviving line. If that line starts with `@version` and the value is `3`, it returns `true`; any other first line returns `false` without scanning further. This means `@version = 3` appearing later in the file does NOT count - the version marker must be the first statement, which the main parser enforces too.

### Why a leading BOM is tolerated

Windows config files authored in editors may begin with a UTF-8 BOM. The scanner trims `\u{feff}` from the first line before matching, so a BOM does not hide the version directive.

### Why the value must be exactly `3`

Only v3 is accepted by this parser. `@version = 2` correctly returns `false` (so it is routed to the v2 parser), and the `parse` path treats any first statement other than `@version = 3` as a hard error. The `=3` form (no spaces) is accepted because the value is trimmed.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [is_v3_file](is_v3_file.md) |
| Case | Insensitive on directive name and value |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| File wrapper | [is_v3_file](is_v3_file.md) |
| Main parser | [parse](parse.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
