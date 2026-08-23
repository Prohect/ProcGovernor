# Slot struct (bin/pg_worker.rs)

Per-thread state shared between a worker thread and the reporter (main) thread.

## Members

| Member | Type | Purpose |
|--------|------|---------|
| `tid` | `AtomicU32` | Thread id, registered by the worker once it starts. `0` means not yet started. |
| `duty` | `AtomicU32` | Current duty percentage (0-100) for this thread; rewritten at `-flip` time. |
| `cur_cpu` | `AtomicU32` | Last sampled `GetCurrentProcessorNumber()`. `u32::MAX` means not sampled yet. |

## Remarks

All fields are atomics so the reporter never blocks a hot worker thread on a lock - a busy-spinning thread would otherwise stall (or itself get descheduled by the governor under test) while the reporter reads its state, corrupting the measurement.

`cur_cpu` is the ground-truth cross-check value. It is sampled *inside* the worker's own execution site once per duty window (see [`worker_main`](worker_main.md)), not by the reporter. This is intentional: a governor pin ("I pinned this thread to these cores") is only verifiable if it is observable in the thread's **own** execution location. If `pg_worker` instead read the current CPU from the reporter thread, it would report wherever the reporter happened to run, not where the worker actually landed.

`Slot` instances are leaked from `main` via `Box::leak` and handed to workers as plain `&'static [Slot]`. There is no `Arc` or mutex on the hot path: leaking is safe here because `pg_worker` is a short-lived diagnostic process that exits after `-run`, and it lets the worker loop run lock-free.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Created by** | [`main`](main.md) |
| **Consumed by** | [`worker_main`](worker_main.md) |

## See Also

| Topic | Link |
|-------|------|
| Worker loop | [worker_main](worker_main.md) |
| Entry point | [main](main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
