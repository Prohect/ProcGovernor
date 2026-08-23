# Engine::set_tracking method (engine3/stats.rs)

Records the `track` exit-report depth and display name for a pid. It is called by `apply_rule` when a rule carries a non-zero `track`, so that when the process exits the tuned `track=N` report is emitted.

## Syntax

```rust
pub fn set_tracking(&mut self, pid: u32, track: u32, name: &str)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process id to mark for tracking. |
| `track` | `u32` | Number of top threads (by CPU cycles) to report on exit. `0` disables. |
| `name` | `&str` | Process display name, stored for the report. |

## Return value

This method returns `()`. Effects are in the pid's `track` and `name` fields.

## Remarks

`set_tracking` is idempotent: it can be called every loop for a tracked process without side effects beyond updating `track`/`name`. If the pid does not yet exist, it is created (with `PidState::new`), so a process that is tracked but whose first loop already called `set_alive` is served by the existing state.

It is only called when `rule.track != 0` (in `apply_rule`), so untracked processes never allocate the report path. When `track` is 0, the pid's `track` stays 0 and `drop_process_by_pid` skips the report.

The tracking depth and the report are the v2 diagnostics feature carried forward: the top `track` threads by `last_cycles` are printed with their module and snapshot row when the process exits. See [Engine::drop_process_by_pid](Engine_drop_process_by_pid.md).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule` |
| **Dependencies** | [PidState](PidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Report consumer | [Engine::drop_process_by_pid](Engine_drop_process_by_pid.md) |
| Creates state | [Engine::set_alive](Engine_set_alive.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
