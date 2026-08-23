# Engine::new method (engine3/stats.rs)

Creates a new engine with an empty per-pid state map and the given global hysteresis defaults. It is the constructor used both at startup and on v3 config hot reload (which replaces the whole engine).

## Syntax

```rust
pub fn new(hyst: Hysteresis) -> Self
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `hyst` | `Hysteresis` | The global hysteresis defaults for the engine. Per-pool overrides win where present. |

## Return value

`Engine` -- a new, empty engine.

## Remarks

The engine is created empty; per-pid state is built lazily by `set_alive`/`set_tracking`. This keeps the cost of a fresh engine proportional to the pids it never touches -- a rule with only `track=` never pays for pool state.

`new` is also what `hotreload` calls to reset the engine on a config change. The empty creation is intentional: replacing the old engine with a fresh one discards all handles, placements, and streaks because they reference pool indices of the old config. The reset price is documented in [hotreload](../mod.rs/hotreload.md).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs` (startup), `hotreload` (reload) |
| **Dependencies** | [Hysteresis](../../config3/mod.rs/Hysteresis.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Lazy state creation | [Engine::set_alive](Engine_set_alive.md) |
| Reset on reload | [hotreload](../mod.rs/hotreload.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
