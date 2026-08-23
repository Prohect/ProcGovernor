# TranslatedRule struct (migrate.rs)

A private intermediate holding one translated rule during migration: the plain `key=value` base fields and the repeatable policies (pools and ideals) kept separate.

## Syntax

```rust
#[derive(Default)]
struct TranslatedRule {
    base: Vec<String>,
    policies: Vec<String>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `base` | `Vec<String>` | The order-free `key=value` fields, e.g. `prio=high`, `aff=*ecore`, `track=5`. |
| `policies` | `Vec<String>` | The repeatable policy lines, e.g. `prime+={ cpus=*567 }`, `ideal+={ cpus=*p; on=a.dll }`. |

## Remarks

### Why base and policies are kept apart

`emit_rule` writes the base fields onto the rule's own line and each policy onto its own `;`-continuation line, which is the wrapping style DESIGN_V3.md 2.5 prefers. Splitting them here means an emitted rule stays readable and, more importantly, each pool/ideal can keep its own `cpus` subset rather than being merged (see [translate_prime](translate_prime.md) on the design-6 anti-merge rule).

### Why it is private

`TranslatedRule` is a builder used only inside `migrate_content`/`translate_fields`/`emit_rule`. The public surface is the resulting `Migration` text; the intermediary never escapes the module. `#[derive(Default)]` gives an empty builder per rule, populated by `translate_fields`.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Produced by | [translate_fields](translate_fields.md) |
| Consumed by | [emit_rule](emit_rule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Builder | [translate_fields](translate_fields.md) |
| Emitter | [emit_rule](emit_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
