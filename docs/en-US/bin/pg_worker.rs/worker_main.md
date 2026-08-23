# worker_main function (bin/pg_worker.rs)

The busy-burn loop run by each spawned worker thread.

## Syntax

```rust
fn worker_main(slot: &Slot, run_until: Option<Instant>)
```

## Parameters

| Parameter | Type | Purpose |
|-----------|------|---------|
| `slot` | `&Slot` | The worker's own per-thread shared state (tid, duty, current CPU sample). |
| `run_until` | `Option<Instant>` | Wall-clock deadlin; `None` = run forever until the harness kills the process. |

## Return value

None - the function runs in a loop and exits only when `run_until` is reached.

## Remarks

Each call runs in its own spawned thread (created by [`main`](main.md)), so every worker is an independent OS thread that the governor can individually pin, boost, and demote - which is the whole point: to prove placement on *live threads*, not on a simulated workload.

The loop body for each 10 ms `WINDOW` step is:

1. Load the current `duty` (relaxed). The `-flip` feature rewrites this atomically from the reporter thread, so the worker picks up the rotated assignment on its next window without a lock.
2. Burn for `WINDOW * duty / 100` via [`burn`](burn.md). For 100% duty this burns the entire window and **does not sleep** - a pure spin whose cycle delta is dominated by real work, which is what makes a "fully hot" thread read unambiguously as always-on to the governor.
3. If `duty < 100`, sleep for the remaining `WINDOW - spent`. The sleep is computed from *measured* elapsed time rather than assuming the burn took exactly `WINDOW * duty`, so jitter in the burn does not push the window over its budget and distort the duty ratio.
4. Sample `GetCurrentProcessorNumber()` into `slot.cur_cpu` (relaxed). This is the ground-truth pin check: the value is read inside the worker's own execution site, so it reflects where the OS actually ran this thread during this window - not where the reporter happened to be.
5. Break if `run_until` has passed; otherwise loop.

The `duty < 100` sleep branch is essential. A 100%-duty thread must never sleep, or the governor's per-thread cycle delta would mix real work with idle and the "always on" signal would be ambiguous. Conversely, partial-duty threads must sleep the *remainder* of a fixed window, not a fixed sleep, so that the fraction of busy time in each 10 ms window stays at `duty%` regardless of CPU frequency or timer resolution.

`slot.tid` is stored once at entry (release ordering) so the reporter knows the thread has started before it tries to open a handle to it.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | [`main`](main.md) via `std::thread::spawn` |
| **Uses** | [`burn`](burn.md), [`WINDOW`](WINDOW.md), [`Slot`](Slot.md) |
| **Win32 API** | `GetCurrentThreadId`, `GetCurrentProcessorNumber` |

## See Also

| Topic | Link |
|-------|------|
| Worker state | [Slot](Slot.md) |
| Busy-spin helper | [burn](burn.md) |
| Duty window | [WINDOW](WINDOW.md) |
| Entry point | [main](main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
