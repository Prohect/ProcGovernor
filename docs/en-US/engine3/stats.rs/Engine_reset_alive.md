# Engine::reset_alive method (engine3/stats.rs)

Marks every tracked pid dead (`alive = false`) at the start of a polling loop iteration. It is the first half of the per-pid liveness sweep: processes that are still running get re-marked alive by `set_alive`/`touch_alive` during snapshot processing, and anything left dead is a candidate for `drop_process_by_pid`.

## Syntax

```rust
pub fn reset_alive(&mut self)
```

## Parameters

This method takes no parameters.

## Return value

This method returns `()`. Effects are in every `PidState::alive`.

## Remarks

### Scoped reset (the v2 fix)

`reset_alive` clears **only** the `alive` flag. It does not clear streaks, placements, handles, or ideal assignments. This is the v2 bug 1 fix applied at the enforcement level: v2's `reset_alive` (and its streak update) treated the whole scheduler as one mutable blob, so one idle process could wipe another's accumulated state. Here each `PidState` owns its streaks and placements, and resetting only `alive` means an idle process keeps its history across loops.

### The lifecycle

1. `reset_alive` at the start of the loop marks all pids dead.
2. `set_alive`/`touch_alive` mark each pid actually applied (and, for `set_alive`, create state on first sight).
3. A pid that was not applied remains `alive = false`; `main.rs` then calls `drop_process_by_pid` for it.

The loop in `main.rs` calls `reset_alive` once per iteration and `set_alive` per applied process, so a process that exits between snapshots is discovered within one loop and cleaned up.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs` main loop |
| **Dependencies** | [PidState](PidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Counterpart | [Engine::set_alive](Engine_set_alive.md), [Engine::touch_alive](Engine_touch_alive.md) |
| Cleanup of unmarked pids | [Engine::drop_process_by_pid](Engine_drop_process_by_pid.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
