# translate_ideal function (migrate.rs)

Translates the v2 ideal field into zero or more `ideal+={ ... }` rules, one per `*alias@mods` segment, in original order.

## Syntax

```rust
fn translate_ideal(spec: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> Vec<String>
```

## Parameters

`spec: &str`

The v2 ideal field, e.g. `*pN01@audio.dll;*pN56@engine.dll`.

`known_aliases: &HashSet<String>`

Lowercased alias names defined so far.

`line_no: usize`

Used in warnings.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`Vec<String>` - the `ideal+={ ... }` lines.

## Remarks

### Ideal must start with `*`

v2 rejected an ideal spec that did not start with `*`, and so does v3's ideal syntax. A spec that does not start with `*` is dropped with a warning, since emitting it would be a v3 hard error.

### One ideal per `*segment`

The spec is split on `*` and processed segment by segment (skipping the empty leading part). Each segment is `cpus@mods` (mods optional); the cpu part goes through `segment_cpus` and the module part through `translate_modules`. The result is `ideal+={ cpus=...; on=... }` or `ideal+={ cpus=... }` when there are no modules. Order is preserved so each ideal keeps its own cpu subset and filter.

### Why not merge into one ideal

Like the prime chain, merging segments into one ideal would collapse distinct `cpus`/`on` pairs into a single rule, losing the per-module mapping. Keeping one ideal per segment is the only way to preserve the original intent.

### Empty cpus

A segment with no cpu part (or whose cpu part resolves to empty) is dropped with a warning. An ideal with no cpus is invalid in v3, so dropping is the safe translation.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_fields](translate_fields.md) |
| Uses | [segment_cpus](segment_cpus.md), [translate_modules](translate_modules.md) |
| Produces | [IdealRule](../mod.rs/IdealRule.md) lines |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Field mapper | [translate_fields](translate_fields.md) |
| Segment cpu resolution | [segment_cpus](segment_cpus.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
