# parse_directive function (config3/mod.rs)

Parses one `@name = value` directive line and writes the result into the `Config`. Directives set the global hysteresis constants or the version marker.

## Syntax

```rust
fn parse_directive(text: &str, line_no: usize, statement_idx: usize, cfg: &mut Config)
```

## Parameters

`text: &str`

The full directive line, e.g. `@entry = 0.30`.

`line_no: usize`

The 1-based physical line number, used in errors.

`statement_idx: usize`

The 0-based statement index within the file; used to enforce that `@version` is first.

`cfg: &mut Config`

The destination for parsed values, errors, and warnings.

## Return value

None. Diagnostics are pushed onto `cfg.errors`.

## Remarks

### Recognized directives

| Directive | Parse target | Notes |
|-----------|--------------|-------|
| `@version` | selector | Must be the first statement and value `3`. |
| `@entry` | `cfg.constants.entry` | `f64`; must be finite. |
| `@keep` | `cfg.constants.keep` | `f64`; must be finite. |
| `@streak` | `cfg.constants.streak` | `u8`. |

Any other `@name` is an unknown-directive error. `@version` appearing anywhere but the first statement is an error, as is a value other than `3`.

### Why `@version` is validated here too

`is_v3_content` does a fast pre-scan, but `parse` is the source of truth. The parser wants to report exactly why a non-v3 file is rejected, so a first statement that is not `@version = 3`, or a later `@version`, both produce a precise line-numbered error rather than a generic "not v3".

### NaN rejection

`@entry = NaN` and `@keep = NaN` are rejected by requiring `v.is_finite()`. This is a strictness point: a non-finite threshold would make every hysteresis comparison meaningless, and v3 treats a config that produces nonsense as a hard error. `@streak` is parsed as `u8`, so out-of-range integers are an error.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse](parse.md) |
| Mutates | [Config](Config.md) `constants`, `errors` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Main parser | [parse](parse.md) |
| Result type | [Config](Config.md) |
| Content detection | [is_v3_content](is_v3_content.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
