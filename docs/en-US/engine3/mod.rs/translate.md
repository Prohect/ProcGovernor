# translate function (engine3/mod.rs)

Splits a parsed v3 config into the legacy process-level `ConfigResult` and the engine-side `Rule3` list. It is the piece that lets the main loop reuse the v2 `apply_process_level` verbatim: every process-level field a rule carries (priority, IO, memory, affinity, job object) is copied into a `ProcessLevelConfig`, and everything else (name set, cadence, track, pools, ideals) stays on the engine-facing rule.

## Syntax

```rust
fn translate(cfg: &config3::Config, topo: Topology) -> Loaded3
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `cfg` | `&config3::Config` | The parsed v3 config. |
| `topo` | `Topology` | The detected topology, stored into the produced `Runtime3`. |

## Return value

`Loaded3` -- the translated engine runtime (`rules`, `hyst`, `topo`) plus the graded legacy `ConfigResult`.

## Remarks

A `ProcessLevelConfig` is emitted for **every** rule name, even when the rule carries no process-level fields. The main loop matches processes through these grade buckets, so a pool-only or track-only rule must still be discovered there; an all-defaults `ProcessLevelConfig` applies nothing at the process level but makes the bucket present. The bucket key is `rule.every` so each cadence grade is applied independently.

Two translation decisions are worth noting:

- `job_object_affinity_spec` is set to the formatted cpu set rather than the raw spec string. v2 keys job objects by their raw spec string, and the formatted cpu set is an equally stable, collision-free key after cpu aliases are resolved.
- The `Rule3` name set (`names`) is cloned as-is. The parser has already resolved duplicate names last-wins, so each name belongs to exactly one rule.

`translate` is module-private (no `pub`): it is a pure helper for `load`, and no external module needs it. It is documented here because it is the load pipeline's core transformation, and because understanding the split is required to read `Rule3` vs `Loaded3`.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `load` |
| **Dependencies** | [Rule3](Rule3.md), [Runtime3](Runtime3.md), [Loaded3](Loaded3.md), [ProcessLevelConfig](../../config.rs/ProcessLevelConfig.md), [ConfigResult](../../config.rs/ConfigResult.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Produced rules | [Rule3](Rule3.md) |
| Produced runtime | [Runtime3](Runtime3.md) |
| Produced load result | [Loaded3](Loaded3.md) |
| Entry point | [load](load.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
