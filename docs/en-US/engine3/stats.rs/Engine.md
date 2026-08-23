# Engine struct (engine3/stats.rs)

The top-level engine runtime state. It owns the per-pid state map and the global hysteresis defaults. `stats` re-exports `Engine` at the crate root (`pub use stats::Engine`), so outside modules refer to it as `engine3::Engine`. It is created per process (one engine drives all processes) and reset wholesale on v3 config hot reload.

## Syntax

```rust
#[derive(Debug)]
pub struct Engine {
    pub pids: HashMap<u32, PidState>,
    pub hyst: Hysteresis,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `pids` | `HashMap<u32, PidState>` | Per-(pid) engine state, created lazily on first touch (`set_alive`, `set_tracking`), removed on exit (`drop_process_by_pid`). |
| `hyst` | `Hysteresis` | Global hysteresis defaults (`entry`/`keep`/`streak`). Per-pool overrides win where present (design 3 pool key `hyst`). |

## Remarks

`Engine` is the single mutable state handed to `apply_rule`. Its lifetime and reset strategy are what make the v2 streak-reset bug fix work:

- **Per-loop reset is scoped.** `reset_alive` only clears the `alive` flag of every `PidState`, never any other field. Streaks, placements, and handles are untouched. The loop then re-marks only the pids it actually applied via `set_alive`/`touch_alive`; a pid that was not applied this loop stays `alive = false` and is later dropped.
- **Creation is lazy.** `set_alive` creates a `PidState` on first sight, and the pool/streak maps inside it are created lazily too, so track-only rules never pay for pool state they do not need.
- **State survives within a process lifetime.** Because reset only touches `alive`, a process that is alive but momentarily idle keeps its streaks and placements across loops; those are not blanket-cleared as v2 did.
- **Hot reload resets the whole engine.** `hotreload` replaces the `Engine` with `Engine::new(...)`, discarding handles, placements, and streaks. That is intentional: placement bookkeeping references pool indices of the old config, and carrying them into the new one would misattribute keep/demote decisions (see [hotreload](../mod.rs/hotreload.md)).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs`, `engine3::apply_rule`, `hotreload` |
| **Dependencies** | [PidState](PidState.md), [Hysteresis](../../config3/mod.rs/Hysteresis.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Per-pid state | [PidState](PidState.md) |
| Re-export | [engine3](../mod.rs/README.md) |
| Reset on reload | [hotreload](../mod.rs/hotreload.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
