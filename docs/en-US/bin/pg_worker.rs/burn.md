# burn function (bin/pg_worker.rs)

Busy-spins the calling thread for a `Duration`, performing real retired work the optimizer cannot delete.

## Syntax

```rust
fn burn(d: Duration)
```

## Parameters

| Parameter | Type | Purpose |
|-----------|------|---------|
| `d` | `Duration` | How long to spin the current thread. |

## Return value

None.

## Remarks

`burn` advances a 64-bit LCG through `black_box` on every step, so the compiler cannot fold the loop away and the CPU actually retires instructions. This matters for two reasons:

- **The governor sees real cycles.** [`QueryThreadCycleTime`](https://learn.microsoft.com/en-us/windows/win32/api/winnt/nf-winnt-querythreadcycletime) reads hardware cycle counters; an empty or optimized-out spin loop would report near-zero cycles and the governor would read the worker as "idle" and demote it. A `black_box`-fed LCG guarantees retired, non-eliminable work.
- **The duty ratio is honest.** Each `burn(WINDOW * duty% / 100)` call produces a cycle count proportional to its duration, so a 50%-duty thread yields about half the cycles of a 100%-duty thread. That proportional delta is exactly what the governor's entry/keep thresholds compare against.

The loop terminates by elapsed wall time (`Instant::now() < d`), not by iteration count, so a changing CPU speed or a preemption skews the *duration* rather than silently adding or dropping iterations.

If `d.is_zero()`, the function returns immediately. This short-circuits the `duty = 0` case (a thread servicing a 0%-duty window) so it does not even enter the loop - the governor should see essentially zero cycles from a truly idle worker, and a zero-length spin should contribute nothing.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | [`worker_main`](worker_main.md) |

## See Also

| Topic | Link |
|-------|------|
| Worker loop | [worker_main](worker_main.md) |
| Duty window | [WINDOW](WINDOW.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
