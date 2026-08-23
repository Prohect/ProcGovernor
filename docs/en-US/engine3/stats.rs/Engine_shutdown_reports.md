# Engine::shutdown_reports method (engine3/stats.rs)

End-of-run sweep that emits the `track=N` exit report for every remaining tracked pid. It exists because with bounded `-loop` runs, tracked pids usually outlive the loop, so shutdown is the only place their report can be observed -- v2 only reported on process death.

## Syntax

```rust
pub fn shutdown_reports(&mut self)
```

## Parameters

This method takes no parameters.

## Return value

This method returns `()`. Effects are in `self.pids` (emptied) and the log (one report per tracked pid).

## Remarks

The method copies the pid keys into a `Vec` first (so it can iterate while removing), then calls `drop_process_by_pid` for each. This delegates all the actual work -- handle close, module-cache drop, and report formatting -- to the shared teardown, so the sweep cannot drift from the per-process-exit path.

It is called by `main.rs` at the end of a bounded run. Because `drop_process_by_pid` removes each pid from `self.pids`, the engine is left empty after the sweep, ready to be dropped.

The sweep is unconditional: it calls `drop_process_by_pid` for every pid still present, tracked or not. For an untracked pid (`track == 0`) that means just closing handles and dropping the module cache. For a tracked pid it also prints the report -- which is the whole point, since a tracked pid that would never "exit" during the bounded run still gets its diagnostic.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `main.rs` (end of a bounded run) |
| **Callees** | `Engine::drop_process_by_pid` |
| **Dependencies** | [PidState](PidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Delegates to | [Engine::drop_process_by_pid](Engine_drop_process_by_pid.md) |
| Tracking set by | [Engine::set_tracking](Engine_set_tracking.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
