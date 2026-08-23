# migrate module (ProcGovernor)

The `migrate` module converts a v2 config to v3 (DESIGN_V3.md section 6), behind the `-migrate` CLI mode. The translation is structural, not semantic: the v2 source is walked line by line (never via the v2 `ConfigResult` maps) so rule order survives and comments carry over verbatim. It is byte-preserving for non-ASCII process names (UTF-8 in, UTF-8 out), and original name case is kept because the v3 parser lowercases at parse time. The v2 mini-languages die here per design 2.1: `?N`/`??N` -> `track=N`, the `@` cpuset flag -> `reset_ideal=true`, `@` module separators -> `on=`, and `*a*b` chaining -> repeated `prime+=`/`ideal+=` (one pool per segment so each segment keeps its own cpu subset).

## Structs

| Name | Description |
|------|-------------|
| [Migration](Migration.md) | Result of a v2 -> v3 migration: output text, warnings, and item counts. |

## Functions

| Name | Description |
|------|-------------|
| [migrate_content](migrate_content.md) | Translates v2 config content into a v3 `Migration`. |
| [migrate](migrate.md) | `-migrate` entry point: reads `-in`, writes `-out`, re-parses the result. |

## Internal helpers

Private helpers that carry the field-by-field translation logic.

| Name | Description |
|------|-------------|
| [TranslatedRule](TranslatedRule.md) | One translated rule: plain key=value fields plus repeatable policies. |
| [translate_cpu_spec](translate_cpu_spec.md) | Converts v2 `;`-separated cpu specs to v3 `,` lists. |
| [checked_cpu_spec](checked_cpu_spec.md) | Guarded variant that drops unparseable specs with a warning instead of emitting a v3 hard error. |
| [segment_cpus](segment_cpus.md) | Resolves a chain segment's cpu part, preferring known aliases over literals. |
| [translate_modules](translate_modules.md) | Converts a v2 `;` module list to a v3 `on=` comma list. |
| [translate_prime](translate_prime.md) | Translates the v2 prime field into a track value and one or more pools. |
| [translate_ideal](translate_ideal.md) | Translates the v2 ideal field into one `ideal+=` per segment. |
| [prio_field](prio_field.md) | Translates one v2 priority field, dropping unknown values with a warning. |
| [translate_fields](translate_fields.md) | Maps the v2 positional fields onto v3 key=value fields. |
| [emit_rule](emit_rule.md) | Emits one rule with its policy lines in the preferred `;`-continuation style. |

## See Also

| Topic | Link |
|-------|------|
| V3 design spec | [DESIGN_V3.md](../../../../DESIGN_V3.md) |
| V3 config DSL | [config3 module](../mod.rs/README.md) |
| v2 config parser | [config.rs](../../config.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
