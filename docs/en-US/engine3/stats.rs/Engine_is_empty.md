# Engine::is_empty method (engine3/stats.rs)

Reports whether the engine has no per-pid state at all. It is the cheap predicate callers use to decide whether any loop work is needed.

## Syntax

```rust
pub fn is_empty(&self) -> bool
```

## Parameters

This method takes no parameters.

## Return value

`bool` -- `true` when the per-pid map is empty, `false` otherwise.

## Remarks

`is_empty` is a thin wrapper over `self.pids.is_empty()`. It is called in the main loop before work to avoid iterating over an empty engine, and it is the natural early-out when no process has ever been applied (e.g. before any v3 rule has matched, or after a hot reload reset that has not yet re-applied anything).

Unlike a `pids.len() == 0` check, using `is_empty` is idiomatic and communicates intent. It is also stable with respect to lazy creation: an engine is only non-empty after `set_alive`/`set_tracking` has inserted at least one pid.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs` loop |
| **Dependencies** | None |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Populates it | [Engine::set_alive](Engine_set_alive.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
