# Runtime3 struct (engine3/mod.rs)

The v3 runtime that sits next to the translated `ConfigResult` in the main loop. It holds the ordered `Rule3` list, the global hysteresis defaults, and the detected topology. The topology is fixed for the process lifetime: cpu hot-add is not a scenario this tool targets, so `Runtime3` is built once at load and only replaced wholesale on a successful hot reload.

## Syntax

```rust
#[derive(Debug)]
pub struct Runtime3 {
    pub rules: Vec<Rule3>,
    pub hyst: Hysteresis,
    pub topo: Topology,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `rules` | `Vec<Rule3>` | The v3 rules in declaration order. This order is the tie-breaker for both pool pick order inside a process and ledger claim order across processes. |
| `hyst` | `Hysteresis` | Global hysteresis defaults (`entry`/`keep`/`streak`). Per-pool overrides win where present; `apply_rule` resolves `pool.hyst.unwrap_or(global)`. |
| `topo` | `Topology` | Detected physical-core topology (groups, classes, logical indices). Used by `build_ledger` and `apply_rule` to map flat logical cpus to physical core indices. |

## Remarks

`Runtime3` deliberately carries the topology alongside the rules: the ledger and the placement both need to fold logical cpu indices into physical cores (the allocation unit), and the topology only changes on hardware change, so passing it once around is simpler and cheaper than re-detecting per loop.

`rule_for` is the only method. It exists because `main.rs` matches a process name to a rule before deciding whether to run pools, ideals, or just track. Names are unique by parser construction, so it never has to disambiguate.

`Runtime3` is replaced on hot reload (`hotreload`) with the freshly loaded runtime; the old one is dropped. Because the running `Engine` is reset at the same time, the `Runtime3` and `Engine` never disagree about pool indices.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` (loop, `apply_config`), `build_ledger`, `apply_rule`, `hotreload` |
| **Dependencies** | [Rule3](Rule3.md), [Hysteresis](../../config3/mod.rs/Hysteresis.md), [Topology](../../topology.rs/Topology.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| The rules held | [Rule3](Rule3.md) |
| Look up a rule by name | [Runtime3::rule_for](Runtime3_rule_for.md) |
| Create from a config | [load](load.md) |
| Reset on config change | [hotreload](hotreload.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
