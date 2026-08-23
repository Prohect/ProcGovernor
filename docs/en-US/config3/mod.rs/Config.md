# Config struct (config3/mod.rs)

The aggregate result of parsing a v3 config file. It holds the global constants, the eagerly-resolved aliases, the ordered rule list, and the diagnostic buffers (errors and warnings) plus the counters used by the report.

## Syntax

```rust
#[derive(Debug, Default)]
pub struct Config {
    pub constants: Hysteresis,
    pub aliases: HashMap<String, Vec<u32>>,
    pub rules: Vec<Rule>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub groups_count: usize,
    pub duplicate_rules_count: usize,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `constants` | [Hysteresis](Hysteresis.md) | Global hysteresis defaults from `@entry`/`@keep`/`@streak`. |
| `aliases` | `HashMap<String, Vec<u32>>` | Aliases resolved eagerly to flat indices at define time. |
| `rules` | `Vec<Rule>` | Parsed rules, in source order, with duplicate-name moves already applied. |
| `warnings` | `Vec<String>` | Non-fatal diagnostics, each with a `Line N:` prefix. |
| `errors` | `Vec<String>` | Fatal diagnostics. A non-empty `errors` means the config is invalid. |
| `groups_count` | `usize` | Number of group headers parsed. |
| `duplicate_rules_count` | `usize` | Number of duplicate-name resolutions (last-wins). |

## Methods

`Config` also provides the public plumbing used by the `-validate` consumer:

- `is_valid()` -> `bool`: true when `errors` is empty.
- `print_report()`: logs the summary line, pools/ideals/processes counts, duplicate count, and every warning/error.

Both are covered here because they are trivial accessors over the fields above.

## Remarks

### Errors and warnings are separated deliberately

`errors` are hard failures: a config with any error must not run. `warnings` are soft issues that stay valid (e.g. `every=0 clamped to 1`, `has no settings`, duplicate rule, identical pool cpu sets). This separation preserves v3's core rule - nothing silently degrades to a no-op - while still accepting configs that are merely questionable.

### Aliases are resolved at define time

Aliases are stored as flat index `Vec<u32>`, not as strings, so a typo in an alias reference fails at load time with a line number instead of at apply time. This is the "eager evaluation" design: every aliased expression is evaluated once, and any error names the offending token.

### Duplicate resolution modifies the rule list

When a later rule reuses a process name, the earlier rule's copy of that name is stripped (and the rule dropped if it becomes empty) before the later rule is pushed. This keeps the `Vec<Rule>` flat and ordered while preserving v2's last-wins name semantics.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Produced by | [parse](parse.md) |
| Consumed by | [validate_file](validate_file.md) |
| Contains | [Rule](Rule.md), [Hysteresis](Hysteresis.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Parser entry point | [parse](parse.md) |
| Rule type | [Rule](Rule.md) |
| Global constants | [Hysteresis](Hysteresis.md) |
| Validate entry point | [validate_file](validate_file.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
