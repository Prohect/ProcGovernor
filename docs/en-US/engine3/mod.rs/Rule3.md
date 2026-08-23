# Rule3 struct (engine3/mod.rs)

One v3 rule reduced to what the thread-level runtime needs. It strips away the process-level fields (priority, IO, memory, affinity, job object) that `translate` forwards into the legacy `ConfigResult` and keeps only what the per-loop pool engine consumes: the name set a process must match, the `every` cadence, the optional `track` exit-report depth, the ordered pool list, and the ideal-hint rules. Rules are kept in declaration order inside `Runtime3::rules`, and that order defines both pool pick order within a process and ledger claim order across processes (design 3.2 rules 1 and 2).

## Syntax

```rust
#[derive(Debug, Clone)]
pub struct Rule3 {
    pub names: Vec<String>,
    pub every: u32,
    pub track: u32,
    pub pools: Vec<Pool>,
    pub ideals: Vec<config3::IdealRule>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `names` | `Vec<String>` | The process names this rule matches. Duplicate names across rules resolve last-wins in the parser, so at most one rule can own a given name. |
| `every` | `u32` | The lookup cadence (in loop iterations) of the process-level translation. Stored so the legacy grade buckets know which processes to re-apply. |
| `track` | `u32` | Non-zero means log the top `track` threads by CPU cycles when the process exits. `0` disables the exit report. |
| `pools` | `Vec<Pool>` | The `prime+=` pool policies in declaration order; earlier pools pick first. Empty means the rule is process-level and/or ideal-only. |
| `ideals` | `Vec<config3::IdealRule>` | The `ideal+=` soft dispatcher-hint rules in declaration order, applied after the pools (design 4). |

## Remarks

`Rule3` is the engine-facing half of a parsed v3 rule; the process-level half lives in the `ConfigResult` grade buckets that `configure::apply_process_level` already consumes. Keeping the two halves split is what lets `main.rs` reuse the v2 process-level path verbatim while the thread-level path is new.

The `pools` order is load-bearing. It drives (a) which pool a thread belongs to when two pools could claim it, (b) the cross-process ledger claim order in `build_ledger`, and (c) demote-behavior, because the final demote diff compares against the placement snapshot taken before any pool ran.

`Rule3` is why the v3 engine exists at all: one struct owns the entire placement policy (the pool list) with no `mode`/`role`/SMT switches, matching design section 3's "the only placement construct".

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `Runtime3::rule_for`, `build_ledger`, `apply_rule` |
| **Dependencies** | [Pool](../../config3/mod.rs/Pool.md), [IdealRule](../../config3/mod.rs/IdealRule.md) |
| **Produced by** | `translate` (from a parsed `config3::Config`) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Container of rules | [Runtime3](Runtime3.md) |
| Load result | [Loaded3](Loaded3.md) |
| Pool selection and placement | [place](../select.rs/place.md) |
| Make one rule a `Rule3` | [translate](translate.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
