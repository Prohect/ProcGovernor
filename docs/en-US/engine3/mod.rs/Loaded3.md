# Loaded3 struct (engine3/mod.rs)

Output of a successful v3 config load: half engine-facing, half legacy. The engine-facing half is the `Runtime3` (ordered rules, global hysteresis, topology) that the v3 thread path consumes; the legacy half is the `ConfigResult` whose `process_level_configs` grade buckets the existing v2 process-level machinery already knows how to drive. `load` returns one of these, and `main.rs` splits it back apart when it installs the runtime and the config.

## Syntax

```rust
#[derive(Debug)]
pub struct Loaded3 {
    pub runtime: Runtime3,
    pub configs: ConfigResult,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `runtime` | `Runtime3` | The translated v3 rules, global hysteresis, and detected topology. What `apply_rule` and `build_ledger` consume. |
| `configs` | `ConfigResult` | The legacy process-level translation, keyed by `every` grade. What `apply_process_level` consumes. |

## Remarks

`Loaded3` exists so the v3 load produces one homogeneous result that the main loop can install in a single step. `translate` fills both halves from the same parsed rule: the process-level fields (priority, IO, memory, affinity, job object) land in `configs`, while `track`, `pools`, and `ideals` stay on the engine-facing `Rule3`. A rule with neither process-level fields nor pools still gets a `ProcessLevelConfig` entry (an all-defaults one), because the main loop matches processes through those buckets.

The explicit pairing also documents the invariant that the engine runtime and the legacy config always change together on a reload: `hotreload` replaces both `Runtime3` and `ConfigResult` in the same branch, so they cannot drift.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `load` (returns it), `main.rs` (unpacks it into `runtime3` and `configs`) |
| **Dependencies** | [Runtime3](Runtime3.md), [ConfigResult](../../config.rs/ConfigResult.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Engine-facing half | [Runtime3](Runtime3.md) |
| Legacy translation half | [ConfigResult](../../config.rs/ConfigResult.md) |
| Failure marker | [LoadFailed](LoadFailed.md) |
| Producer | [load](load.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
