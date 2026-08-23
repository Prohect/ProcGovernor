# emit_rule function (migrate.rs)

Writes one translated rule into the output buffer, placing the base fields on the rule's own line and each policy on its own `;`-continuation line.

## Syntax

```rust
fn emit_rule(header: &str, tr: &TranslatedRule, out: &mut Vec<String>)
```

## Parameters

`header: &str`

The rule's process-name/group header, e.g. `game.exe` or `tools { pwsh.exe, cmd.exe }`.

`tr: &TranslatedRule`

The translated fields and policies.

`out: &mut Vec<String>`

The output line buffer being built by `migrate_content`.

## Return value

None. Lines are pushed to `out`.

## Remarks

### The wrapping style

Base fields are joined with `; ` and written as `header: field; field`. Each policy is written as `    ; policy`, leading with a `;`-continuation so it lands on its own line. This is the layout DESIGN_V3.md 2.5 prefers for `prime+=`/`ideal+=` blocks, and it is also exactly what the v3 parser's `logical_lines` folds back together (a `;`-starting line continues the previous rule).

### Emitting a rule with no settings

If both `base` and `policies` are empty, `emit_rule` still writes `header:` (a name-only rule). The v3 parser warns on a rule with no settings but does NOT error, so the migration never silently loses a process name - it preserves the name as a reviewable placeholder rather than dropping it.

### Why join with `; ` (semicolon space)

The v3 field separator is `;`, so base fields must be `;`-separated. The single space after each `;` is cosmetic, making the emitted file legible without changing semantics (the parser trims field whitespace).

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [migrate_content](migrate_content.md) |
| Reads | [TranslatedRule](TranslatedRule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Intermediate result | [TranslatedRule](TranslatedRule.md) |
| v3 continuation folding | [../mod.rs/logical_lines](../mod.rs/logical_lines.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
