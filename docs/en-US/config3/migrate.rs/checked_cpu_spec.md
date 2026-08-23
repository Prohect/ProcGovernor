# checked_cpu_spec function (migrate.rs)

A guarded variant of `translate_cpu_spec` for rule fields (job/aff/set/plain prime). It drops an unparseable v2 spec with a warning instead of emitting text that would be a v3 hard error.

## Syntax

```rust
fn checked_cpu_spec(spec: &str, key: &str, line_no: usize, warnings: &mut Vec<String>) -> Option<String>
```

## Parameters

`spec: &str`

The v2 cpu spec.

`key: &str`

The field name being translated (`job`, `aff`, `set`, `prime`), used in the warning.

`line_no: usize`

The 1-based physical line, used in the warning.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`Option<String>`:

- `Some(v3_text)` when the spec survives translation.
- `None` when the spec is empty, `"0"`, or unparseable, in which case a warning was pushed.

## Remarks

### Why not just translate everything

V2 resolved an unparseable cpu spec to an empty set (i.e. "no setting"), so dropping it here is faithful to v2's actual behavior. Emitting the garbage text (e.g. `set=abc`) into a v3 file, by contrast, would be a hard error because v3 is strict. To keep the migrated file valid and the meaning the same, the translator drops the value and adds a warning so the user knows a field was lost.

### The empty / `0` case

`""` and `"0"` are the v2 sentinel for "no cpu restriction", so they become `None` without a warning - that is intentional, not an error. `*alias` references pass through unchanged because the v3 parser owns alias validation (an undefined alias is a v3 parse error, which the re-parse in `migrate` will catch).

### The non-alias validation window

For a spec that is not `*`, `*0`... this calls the v2 `parse_cpu_spec(spec)`. If that returns empty, the value is not a real v2 cpu set, so it is dropped with a warning. Otherwise `translate_cpu_spec` normalizes `;` to `,`.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_fields](translate_fields.md), [translate_prime](translate_prime.md) |
| Uses | [parse_cpu_spec](../../config.rs/parse_cpu_spec.md), [translate_cpu_spec](translate_cpu_spec.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Plain translator | [translate_cpu_spec](translate_cpu_spec.md) |
| Field mapper | [translate_fields](translate_fields.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
