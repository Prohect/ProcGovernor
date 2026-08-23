# is_v3_file function (config3/mod.rs)

Reads a config file from disk and reports whether it is v3 content.

## Syntax

```rust
pub fn is_v3_file(path: &str) -> bool
```

## Parameters

`path: &str`

The filesystem path to the config file.

## Return value

`bool` - `true` when the file content passes `is_v3_content` (i.e. its first non-comment statement is `@version = 3`), and `false` when the file cannot be read or is not v3.

## Remarks

This is the file-level convenience wrapper around [is_v3_content](is_v3_content.md). Reading failures (missing file, permission error, non-UTF-8) surface as `false` rather than a panic; the caller decides how to report the inability to open the file, since detection and error reporting are separate concerns here. The `is_ok_and` short-circuit means an unsuccessful read never even runs the content scan.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Calls | [is_v3_content](is_v3_content.md) |
| Errors | Swallowed; returns `false` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Content detector | [is_v3_content](is_v3_content.md) |
| Validate entry point | [validate_file](validate_file.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
