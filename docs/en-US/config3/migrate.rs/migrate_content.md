# migrate_content function (migrate.rs)

Translates v2 config content into v3 and returns a `Migration`. It is the core of the `-migrate` path.

## Syntax

```rust
pub fn migrate_content(content: &str) -> Migration
```

## Parameters

`content: &str`

The raw v2 config text.

## Return value

`Migration` - the translated output plus warnings and item counts.

## Remarks

### The translation is line-by-line

The v2 source is walked one line at a time, never through the v2 `ConfigResult` maps. This keeps rule order intact and lets comments and blank lines carry over verbatim, preserving the original file's section scaffolding. Non-ASCII process names round-trip byte-identically (UTF-8 in, UTF-8 out) and original name case is kept, because the v3 parser lowercases at parse time so matching is unaffected.

### Statement dispatch in `migrate_content`

Per line, in order:

- Blank/comment lines -> emitted verbatim.
- `@` line -> translate a v2 constant name (`@MIN_ACTIVE_STREAK` -> `@streak`, `@KEEP_THRESHOLD` -> `@keep`, `@ENTRY_THRESHOLD` -> `@entry`) when its value parses (u8 / f64 / f64 respectively). A constant that does not qualify is commented out with a `MIGRATION WARNING` line and adds a warning.
- `*` line -> an alias. If the alias name is a valid v3 alias (not empty, `[a-z0-9_]`, not a built-in), it is emitted with `translate_cpu_spec` applied to the value; otherwise it is commented out. Valid aliases are recorded in `known_aliases`.
- A line containing `{` -> a group. Single-line groups (`label { a: b }:fields`) convert the `:`-separated member list to `,` and translate the fields. Multi-line groups keep newlines and indentation, converting member `:` to `,`, and emit the rule's fields on the `}` line.
- Anything else -> a plain v2 rule line `name:f0:f1:...`, split on `:` and passed to `translate_fields`. Lines with an empty process name or fewer than 4 parts (name + 3 fields) are dropped as too short.

### The header is prepended

`migrate_content` starts the output with the `HEADER` constant: `@version = 3` plus a comment block recording the one semantic delta a machine translation cannot hide (v2 prime floated all selected threads over the whole cpu set; v3 `prime+=` defaults to `ratio=1`, which pins threads 1:1 to physical cores). The comment also hints that hand-maintained numeric aliases can be rewritten as `pcores`/`ecores` algebra.

### Splitting on `:` is faithful for plain rules

v2 process names cannot contain `:` (it split on every colon), so a plain `split(':')` reproduces the v2 field layout exactly. This is why the translator never needs the v2 `parse_cpu_spec` for the header; it only uses it inside `checked_cpu_spec`/`segment_cpus`.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Uses | [translate_cpu_spec](translate_cpu_spec.md), [checked_cpu_spec](checked_cpu_spec.md), [segment_cpus](segment_cpus.md), [translate_modules](translate_modules.md), [translate_prime](translate_prime.md), [translate_ideal](translate_ideal.md), [prio_field](prio_field.md), [translate_fields](translate_fields.md), [emit_rule](emit_rule.md) |
| Produces | [Migration](Migration.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| CLI entry point | [migrate](migrate.md) |
| Field mapper | [translate_fields](translate_fields.md) |
| Result type | [Migration](Migration.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
