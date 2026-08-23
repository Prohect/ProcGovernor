# TidState struct (engine3/stats.rs)

Per-thread engine state: the cached thread handle, cycle and time counters, the original priority (captured at first touch and restored on demote), and the last snapshot row kept for the `track=N` exit report.

## Syntax

```rust
pub struct TidState {
    pub handle: Option<ThreadHandle>,
    pub start_address: usize,
    pub last_cycles: u64,
    pub cached_cycles: u64,
    pub last_total_time: i64,
    pub cached_total_time: i64,
    pub original_priority: Option<ThreadPriority>,
    pub last_info: Option<SYSTEM_THREAD_INFORMATION>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `handle` | `Option<ThreadHandle>` | Cached thread handle; `None` until opened. Truly closed on drop. |
| `start_address` | `usize` | Thread entry point (module-relative address), resolved once and reused for module filters and the exit report. `0` until resolved. |
| `last_cycles` | `u64` | The thread's cycle count committed at the end of the previous loop. |
| `cached_cycles` | `u64` | The cycle count measured this loop, not yet committed. |
| `last_total_time` | `i64` | The committed kernel+user time delta base from the previous loop. |
| `cached_total_time` | `i64` | The kernel+user time measured this loop. |
| `original_priority` | `Option<ThreadPriority>` | The thread's priority at first touch, restored on demote. `None` until captured. |
| `last_info` | `Option<SYSTEM_THREAD_INFORMATION>` | The last snapshot row, kept only while `track != 0`, for the exit report. |

## Remarks

### The cached/last split

The pair `cached_*` and `last_*` is the measurement pipeline's core. Each loop:

1. `prefetch_cycles` writes the freshly-queried values into `cached_*`.
2. `measured_deltas` computes `cached_cycles - last_cycles` (the delta since the previous loop) for the selector.
3. `commit_stats` promotes `cached_*` into `last_*` (only when `cached > 0`), so the next loop's delta is measured against a committed baseline.

`last_cycles` starts at 0, so a thread's first measured delta is its total cycle count since start -- not a true inter-loop delta, but the rank ordering is still meaningful (v2 parity).

### Why `original_priority` is separate

`tier1_prio` with `Boost1` boosts from the thread's **original** priority, not its current, so re-applying a boost on an already-boosted thread does not ratchet the priority upward over many loops. The original is captured at first touch (when the handle is opened) and restored on demote.

### Manual Debug impl

`SYSTEM_THREAD_INFORMATION` (the `last_info` row) has no `Debug` impl, so `TidState` gets a manual one that skips it and prints only `start_address`, `last_cycles`, and `original_priority`. The field only feeds the `track=N` report.

### Handle RAII

`handle` is a `ThreadHandle`, whose `Drop` closes the underlying Windows handle. `drop_process_by_pid` drops the `PidState`, which drops each `TidState`, which closes each handle -- so there is no explicit handle-free code path; it is automatic.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Produced by** | `PidState::new` (via `TidState::new`), `prefetch_cycles` |
| **Consumed by** | `prefetch_cycles`, `commit_stats`, `measured_deltas`, `drop_process_by_pid` |
| **Dependencies** | [ThreadHandle](../../winapi.rs/ThreadHandle.md), [ThreadPriority](../../priority.rs/ThreadPriority.md), [Placed](Placed.md) (sibling) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Owned by | [PidState](PidState.md) |
| Measurement write | [prefetch_cycles](prefetch_cycles.md) |
| Delta computation | [measured_deltas](measured_deltas.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
