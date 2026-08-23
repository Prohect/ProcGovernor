# Rule struct (config3/mod.rs)

A single parsed v3 rule: one or more process names plus the process-level keys and the repeatable thread-level policies. Fields are order-free and all optional; what is absent is simply left at its default rather than requiring a `0`/`none` placeholder.

## Syntax

```rust
#[derive(Debug, Clone)]
pub struct Rule {
    pub names: Vec<String>,
    pub prio: Option<ProcessPriority>,
    pub job: Option<Vec<u32>>,
    pub aff: Option<Vec<u32>>,
    pub set: Option<Vec<u32>>,
    pub reset_ideal: bool,
    pub io: Option<IOPriority>,
    pub mem: Option<MemoryPriority>,
    pub every: u32,
    pub track: Option<u32>,
    pub pools: Vec<Pool>,
    pub ideals: Vec<IdealRule>,
    pub line: usize,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `names` | `Vec<String>` | Lowercased process names; more than one for a group rule. |
| `prio` | `Option<ProcessPriority>` | Process priority class. |
| `job` | `Option<Vec<u32>>` | Job-object affinity (`job` key). |
| `aff` | `Option<Vec<u32>>` | Process hard affinity (`aff` key). |
| `set` | `Option<Vec<u32>>` | Process default cpu set (`set` key). |
| `reset_ideal` | `bool` | When `true`, reset thread ideal processors after applying the cpu set (`reset_ideal` key). |
| `io` | `Option<IOPriority>` | IO priority. |
| `mem` | `Option<MemoryPriority>` | Memory priority. |
| `every` | `u32` | Grade/application frequency (number of loops between applies). Default `1`. |
| `track` | `Option<u32>` | Exit-report top-N track count. |
| `pools` | `Vec<Pool>` | Repeatable `prime+={ ... }` pools, in declaration order. |
| `ideals` | `Vec<IdealRule>` | Repeatable `ideal+={ ... }` ideal-processor rules. |
| `line` | `usize` | Source line number (1-based) used in warnings/reports (kept for diagnostics only). |

## Construction

A `Rule` is created by `Rule::new(names, line)` and populated field-by-field by [parse_rule](parse_rule.md) and [parse_field](parse_field.md). The `new` constructor is private: callers go through `parse`. `Rule::has_no_settings` is the private helper that lets the parser warn when a rule carries no settings at all (a likely typo).

## Remarks

### Why keys are optional and order-free

v2 used ten positional colon fields plus per-field mini-languages; adding a field was a breaking change and omission had to be spelled with `0`/`none`. v3 keyed fields mean omission is the default, so a rule that wants only `aff` writes `name: aff=...` and nothing else. This is what makes adding a new key in a later revision non-breaking.

### Duplicate keys are hard errors

Within one rule (or one policy body), repeating a key is a hard error, not silent last-wins, because repeated keys are almost always paste errors and v2's silent overwrite hid them. Duplicate *rules* for the same process name, by contrast, are a warning with last-wins semantics (the name moves to the later rule) because that mirrors v2's HashMap-overwrite behavior on a `Vec<Rule>`.

### How the engine uses the fields

`prio`/`job`/`aff`/`set`/`io`/`mem` are process-level and applied once when the process is first seen. `every` throttles how often a rule is considered. `pools`/`ideals` are thread-level, applied every sampling loop, and each pool redeals its tier-1 placement. `reset_ideal` forces a redistribution of ideal processors after the cpu set changes, so cpu sets and ideals do not fight each other.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Created by | [parse_rule](parse_rule.md) |
| Owned by | [Config](Config.md)'s `rules` vector |
| Depends on | [Pool](Pool.md), [IdealRule](IdealRule.md), [ProcessPriority](../../priority.rs/ProcessPriority.md), [IOPriority](../../priority.rs/IOPriority.md), [MemoryPriority](../../priority.rs/MemoryPriority.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Rule parser | [parse_rule](parse_rule.md) |
| Field parser | [parse_field](parse_field.md) |
| Owning config | [Config](Config.md) |
| Pool type | [Pool](Pool.md) |
| Ideal-rule type | [IdealRule](IdealRule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
