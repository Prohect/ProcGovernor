# IdealRule struct (config3/mod.rs)

One ideal-processor hint rule (DESIGN_V3.md section 4). It is a hint-based counterpart to a pool: instead of pinning threads to a cpuset, it sets a preferred processor hint via `SetThreadIdealProcessorEx`, and restores the previous ideal on demotion. It shares the same hysteresis selector as pools.

## Syntax

```rust
#[derive(Debug, Clone)]
pub struct IdealRule {
    pub cpus: Vec<u32>,
    pub on: Vec<(String, Option<ThreadPriority>)>,
    pub hyst: Option<Hysteresis>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `cpus` | `Vec<u32>` | Resolved flat logical indices that the hint may pick from. Required; must not resolve empty. |
| `on` | `Vec<(String, Option<ThreadPriority>)>` | Start-module filters, lowercased prefixes, each optionally carrying a `!prio`. Empty means "any thread". |
| `hyst` | `Option<Hysteresis>` | Per-rule override; missing components fall back to the globals. |

## Remarks

### Hint, not hard placement

An ideal processor is a scheduling *hint*: the kernel prefers that cpu but is free to run the thread elsewhere. This is weaker than a pool's pin but cheaper and non-invasive, which is why ideals are suitable for threads that should be nudged toward a core class without being locked there. `cpus` is required, and duplicates within one body are hard errors.

### Keys accepted by a body

`ideal+={ ... }` accepts `cpus` (required), `on`, `entry`, `keep`, `streak` - the shared policy keys. It does NOT accept pool-only keys (`ratio`, `n`, `span`, `prio`); providing one is a hard error, because an ideal rule has no placement footprint to size. This is enforced by `parse_ideal` rejecting any key not handled by `parse_policy_kv`.

### Processor-group awareness (fixes v2 bug 4)

v2's ideal-processor paths hardcoded processor group 0 and tracked claimed cores by Number only, which broke on systems with more than 64 logical cpus. In v3 the ideal cpus are the same flat logical index list used everywhere else, so the engine must be group-aware end to end - the design mandates this fix.

### Why it stays a separate type

Ideals and pools differ in enforcement (hint vs pin), in placement (no dealing, no span, no ratio), and in lifecycle (restore-previous-on-demote). Keeping them as distinct types keeps the engine's demotion paths from conflating the two and keeps field validation per-type.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Created by | [parse_ideal](parse_ideal.md) |
| Owned by | [Rule](Rule.md)'s `ideals` vector |
| Depends on | [Hysteresis](Hysteresis.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Rule builder | [parse_ideal](parse_ideal.md) |
| Owning rule | [Rule](Rule.md) |
| Hysteresis values | [Hysteresis](Hysteresis.md) |
| v2->v3 migration of the ideal field | [../migrate.rs/translate_ideal](../migrate.rs/translate_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
