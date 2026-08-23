# hotreload function (engine3/mod.rs)

The v3 counterpart of `config::hotreload_config`. It watches the config file's modification time and, when the file changes, re-runs `load` and installs the new configuration. Unlike the v2 path, a successful reload resets the **whole** engine3 state -- handles, placements, streaks, ideals -- because placement bookkeeping references pool indices of the *old* config.

## Syntax

```rust
#[allow(clippy::too_many_arguments)]
pub fn hotreload(
    cli: &CliArgs,
    configs: &mut ConfigResult,
    runtime3: &mut Option<Runtime3>,
    engine: &mut Engine,
    last_config_mod_time: &mut Option<SystemTime>,
    process_level_applied: &mut List<[u32; PIDS]>,
    full_process_level_match: &mut bool,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `cli` | `&CliArgs` | CLI flags; `config_file_name` is the path to watch. |
| `configs` | `&mut ConfigResult` | The live legacy process-level config, replaced on a successful load. |
| `runtime3` | `&mut Option<Runtime3>` | The live engine runtime, replaced on a successful load. |
| `engine` | `&mut Engine` | The per-(pid,tid) engine state, reset to a fresh `Engine` on a successful load. |
| `last_config_mod_time` | `&mut Option<SystemTime>` | The last-observed file modification time; the change/unchanged signal. |
| `process_level_applied` | `&mut List<[u32; PIDS]>` | Per-iteration applied-pid tracker; cleared on reload so new rules re-apply to already-matched processes. |
| `full_process_level_match` | `&mut bool` | Set to `true` on reload to force a full match on the next iteration. |

## Return value

This function returns `()`. The change/unchanged signal is communicated by side effects: `last_config_mod_time` advances only when a change was processed, and the log line says `reloading...` vs `keeping previous configuration`.

## Remarks

The reload is guarded: it only proceeds when the file's metadata is readable, its modification time is present, and it differs from `last_config_mod_time`. If the file is gone or the time is the same, the function does nothing.

On a detected change, `load` is re-run. There are two outcomes:

- **Success.** The whole engine3 state is reset: `*engine = Engine::new(...)`, `*runtime3 = Some(...)`, `*configs = ...`, the applied-pid list is cleared, and `full_process_level_match = true`. Clearing the applied list is essential: new rules must re-apply to already-matched processes, and forcing a full match on the next iteration re-runs the snapshot parse.
- **Format/parse error.** A file that lost its `@version = 3` fails the v3 parse, which keeps the previous configuration. The log says the file has errors; runtime mode never flips mid-run.

**Why the full engine-state reset is required.** Placement bookkeeping stores pool indices of the current config (e.g. `Placed::pool_idx`, `PidState::placed`). Carrying those into the new config would misattribute keep/demote decisions -- a thread pinned by old pool #2 would be treated as an incumbent of new pool #2 even if that pool is now a different policy. Instead of trying to remap, the design resets to a fresh engine. The price is documented in DESIGN_V3.md step 4: every pin is re-decided from scratch (including streak warm-up), and pins of threads never re-selected linger in the OS until the process exits.

The v2 `hotreload_config` is deliberately *not* called here; `main.rs` dispatches: if `runtime3.is_some()` it calls this function, else the v2 path. This keeps the two config dialects from ever processing each other's files.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` main loop, after snapshot work and before sleep |
| **Callees** | `load`, `Engine::new` |
| **Dependencies** | [Engine](../stats.rs/Engine.md), [Runtime3](Runtime3.md), [ConfigResult](../../config.rs/ConfigResult.md), [CliArgs](../../cli.rs/CliArgs.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Reload invokes | [load](load.md) |
| State reset target | [Engine::new](../stats.rs/Engine_new.md) |
| v2 equivalent | [hotreload_config](../../config.rs/hotreload_config.md) |
| Reload dispatch | [main](../../main.rs/main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
