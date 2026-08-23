# translate_prime function (migrate.rs)

Translates the v2 prime field into a track value and zero or more `prime+={ ... }` pools. It owns the `?N` prefix, the plain-spec case, and the segmented `*a*b` chain case.

## Syntax

```rust
fn translate_prime(spec: &str, known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> (Option<u32>, Vec<String>)
```

## Parameters

`spec: &str`

The v2 prime field, e.g. `?3 *567@a.exe!normal;b.dll`.

`known_aliases: &HashSet<String>`

Lowercased alias names defined so far.

`line_no: usize`

Used in warnings.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`(Option<u32>, Vec<String>)` - the track value and the pool lines.

## Remarks

### `?N` / `??N` tracking prefixes

A leading `?N` sets `track=N` and strips the prefix; a leading `??N` sets `track=N` and, when nothing follows, produces NO pool at all (v2's "track without prime" mode). After stripping the digits, any `x`/`X` (the `?2x` form) is trimmed. If the remaining spec is empty or `0`, no pool is produced.

### Plain spec -> one pool

A spec with no `@` and no `*` chaining resolves through `checked_cpu_spec` and becomes a single `prime+={ cpus=... }`. The `ratio` is left at its v3 default of 1.0, which is the honest semantic delta flagged in the `HEADER` (v2 floated all selected threads; v3 `ratio=1` pins them 1:1).

### Segmented spec -> ONE POOL PER SEGMENT

A spec containing `@` is split on `*` into chain segments. Each segment is `cpus@modules`; the cpu part goes through `segment_cpus` and the module part through `translate_modules`, producing `prime+={ cpus=...; on=... }` (or without `on` when the module list is empty). The design reason (DESIGN_V3.md 6) is that merging segments into one pool would lose the per-module cpu-subset mapping, since a single pool round-robins over the union. Keeping one pool per segment preserves that mapping, and the ledger plus declaration order resolve any cores shared between segments.

### Silence was v2's worst failure mode

A chain segment with no `@` module part, or with empty cpus, is dropped with a warning rather than silently - v2 ignored it too, but `translate_prime` says so because silent data loss is what v3 forbids.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_fields](translate_fields.md) |
| Uses | [checked_cpu_spec](checked_cpu_spec.md), [segment_cpus](segment_cpus.md), [translate_modules](translate_modules.md) |
| Produces | [Pool](../mod.rs/Pool.md) lines |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Field mapper | [translate_fields](translate_fields.md) |
| Segment cpu resolution | [segment_cpus](segment_cpus.md) |
| Module list translation | [translate_modules](translate_modules.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
