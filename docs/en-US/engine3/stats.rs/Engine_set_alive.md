# Engine::set_alive method (engine3/stats.rs)

Marks a pid alive for the current loop, creating its `PidState` on first sight. It is the per-iteration "this process is still here" signal that `apply_rule` calls at the top of its work, and the place where a pid's state is born.

## Syntax

```rust
pub fn set_alive(&mut self, pid: u32) -> &mut PidState
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process id to mark alive. |

## Return value

`&mut PidState` -- mutable access to the pid's state, created if it did not already exist.

## Remarks

The implementation is `self.pids.entry(pid).or_insert_with(PidState::new); s.alive = true; s`. Two consequences:

- **Lazy creation.** A pid's state is made on first sight. The pool/streak maps inside `PidState` are themselves created lazily, so a track-only rule never pays for pool state.
- **Returns the state.** `apply_rule` uses the returned mutable reference to drive `prefetch_cycles`, `set_tracking`, and every pool/ideal decision. This avoids a second map lookup.

### Per-iteration semantics and the v2 fix

`set_alive` is called per iteration (from `apply_rule`) in the same loop that `reset_alive` runs. So a live process is re-marked alive each loop, while a process that exited stays dead and is dropped. Because `reset_alive` only clears the `alive` flag, calling `set_alive` does not disturb any other field: a process that is momentarily idle keeps its streaks and placements (the v2 bug 1 "don't reset on idle" fix, scoped correctly).

`apply_rule` also uses `touch_alive` semantics when it must NOT create state: `prefetch_cycles` etc. operate on the pid only after `set_alive`. The `set_alive`-vs-`touch_alive` distinction is: `set_alive` may create, `touch_alive` never does (used by non-grade loops that must not invent state for pids never applied).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule`, `set_tracking` |
| **Dependencies** | [PidState](PidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Counterpart | [Engine::touch_alive](Engine_touch_alive.md), [Engine::reset_alive](Engine_reset_alive.md) |
| State created | [PidState](PidState.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
