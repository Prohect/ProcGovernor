# Migration struct (migrate.rs)

The result of a v2 -> v3 migration: the emitted v3 text, the migration warnings, and counters describing what was translated.

## Syntax

```rust
pub struct Migration {
    pub output: String,
    pub warnings: Vec<String>,
    pub constants: usize,
    pub aliases: usize,
    pub rules: usize,
    pub groups: usize,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `output` | `String` | The v3 config text, including the header comment block and a trailing newline. |
| `warnings` | `Vec<String>` | Non-fatal migration notes (dropped constants/aliases/segments, literal-not-alias, etc.). |
| `constants` | `usize` | Number of v2 constants translated (e.g. `@MIN_ACTIVE_STREAK`). |
| `aliases` | `usize` | Number of valid v3 aliases emitted. |
| `rules` | `usize` | Number of v2 rules translated to v3. |
| `groups` | `usize` | Number of v2 group headers translated. |

## Remarks

### Why raw text, not a Config

The migration is deliberately structural: it walks the v2 source line by line (rather than going through the v2 `ConfigResult` maps) so rule order survives and comments carry over verbatim. Returning a `String` preserves that byte-for-byte intent. `output` still ends with a trailing newline so it is a well-formed file.

### Warnings document all non-faithful steps

V2 was permissive (unparseable specs resolved to empty, unknown priorities became `none`), while v3 is strict. `warnings` records every place the migration had to drop something or emit a literal instead of an alias, so the user can review the delta. It does not record the header's semantic-delta comment, which is a constant by design.

### Counters are for the report

`migrate` and `migrate_content` use the counters to summarize the migration. They are not the source of truth for correctness - re-parsing the output against live topology is - but they give the user a quick sense of scope.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Produced by | [migrate_content](migrate_content.md) |
| Consumed by | [migrate](migrate.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Translator | [migrate_content](migrate_content.md) |
| CLI entry point | [migrate](migrate.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
