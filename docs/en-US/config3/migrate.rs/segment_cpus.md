# segment_cpus function (migrate.rs)

Resolves the cpu part of one v2 chain segment (`*alias@mods`) during merge. Segment cpu parts are alias references by contract, but alias names can be pure digits (like `*567`), so a literal-look check alone cannot disambiguate.

## Syntax

```rust
fn segment_cpus(cpu_part: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> Option<String>
```

## Parameters

`cpu_part: &str`

The text before `@` in a segment, e.g. `567` (which should be `*567`) or `pN01`.

`known_aliases: &HashSet<String>`

The lowercased alias names defined so far, so the function can prefer a known alias over a literal interpretation.

`line_no: usize`

Used in warnings.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`Option<String>`:

- `Some(v3_text)` where the text is a `*name` alias reference or a literal spec.
- `None` when the cpu part is empty.

## Remarks

### Why known aliases win

In v2, `*a*b` chaining required each segment's cpu part to be an alias reference. So `*567` meant "alias named `567`". The translator must reconstruct that intent: if the cpu part (lowercased) is in `known_aliases`, it is emitted as `*<name>`, exactly as the user wrote it.

### The literal fallback

Alias names can be pure digits, so the part `567` could be either the alias `*567` or the literal cpu index `567`. Because v2 required a known alias here, an unknown-but-parseable literal is unusual; the translator still accepts a parseable literal as a fallback and warns, because emitting the literal is better than dropping the segment. A part that is neither a known alias nor a parseable literal is emitted as-is (as `*name`) with a warning telling the user to fix or drop it.

### Why not just hard-error

The migration aims to produce a reviewable file, not to refuse translation. A chain segment whose cpu part is ambiguous is worth a warning plus an emitted guess, so the user can decide; hard-failing the whole migration would hide the one line that needs attention. This mirrors the "comment out with a warning" style used for bad constants and aliases elsewhere.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_prime](translate_prime.md), [translate_ideal](translate_ideal.md) |
| Uses | [parse_cpu_spec](../../config.rs/parse_cpu_spec.md), [translate_cpu_spec](translate_cpu_spec.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Prime translator | [translate_prime](translate_prime.md) |
| Ideal translator | [translate_ideal](translate_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
