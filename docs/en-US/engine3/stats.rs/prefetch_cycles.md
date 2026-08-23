# prefetch_cycles function (engine3/stats.rs)

Prefetches cycle counters for the threads worth measuring and cleans up dead threads. It is the mirror of v2's `prefetch_all_thread_cycles`: open handles lazily, query `QueryThreadCycleTime`, resolve the start address, and prune any thread that no longer exists. It is called once per pid per loop by `apply_rule` before any selection.

## Syntax

```rust
pub fn prefetch_cycles(
    pid: u32,
    name: &str,
    threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    state: &mut PidState,
    result: &mut ApplyConfigResult,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process id. |
| `name` | `&str` | Process display name, used in error logs. |
| `threads_map` | `&HashMap<u32, SYSTEM_THREAD_INFORMATION>` | This loop's thread snapshot for the process. |
| `state` | `&mut PidState` | The per-process state to update. |
| `result` | `&mut ApplyConfigResult` | Error accumulator for `QueryThreadCycleTime` failures. |

## Return value

This function returns `()`. Effects are in `state` (handles, cached counters, start addresses) and `result` (logged errors).

## Remarks

### Two measurement inputs

It computes two per-thread values:

- **Total time delta** (`kernel + user`, from the snapshot) for every thread -- used to rank which threads are worth opening. `cached_total_time` is set to the total; the delta vs `last_total_time` is the ranking key.
- **Cycle counters** (`QueryThreadCycleTime`) for the picked threads -- the actual activity metric the selector ranks on.

The cap is `get_cpu_set_information().lock().unwrap().len() * 2` (about 2x the logical cpu count), taken from the top time-delta threads plus **every currently-placed** thread. Including placed threads is why a placed thread that fell out of the top set can still be keep-passed or demoted on real numbers instead of an implicit delta of 0.

### Dead-thread cleanup

After building the time-delta list, the function prunes `state.threads` to tids still in `threads_map`, dropping each dead thread's handle. It also prunes `state.placed` and every pool's `streaks` for dead tids. This is what makes the keep-pass and the demote diff safe: a placed/streak entry for a thread that no longer exists would otherwise be treated as "ours" and either kept forever or demoted through a dead handle.

### Handle and address caching

Handles are opened lazily on first pick (`get_thread_handle`); a failure is logged by `get_thread_handle` and the thread is skipped. `start_address` is resolved once from the handle and reused, so module filters and the exit report do not re-resolve per loop. `last_info` is stored only when `state.track != 0`, because it is only used by the exit report.

### Why cap and not measure everything

Measuring every thread's cycle counter is expensive (each is a syscall). The time-delta ranking approximates "which threads actually ran" cheaply from the snapshot, and the 2x cap plus the always-include-placed rule keeps the hot top set and all incumbents measured without enumerating every thread in a 1000-thread process.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule` |
| **Callees** | `get_cpu_set_information`, `get_thread_handle`, `get_thread_start_address`, `QueryThreadCycleTime`, `log_win_error` (via `is_new_error`) |
| **Dependencies** | [TidState](TidState.md), [PidState](PidState.md), [ApplyConfigResult](../../apply.rs/ApplyConfigResult.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Delta computation | [measured_deltas](measured_deltas.md) |
| Commit cache | [commit_stats](commit_stats.md) |
| v2 counterpart | [prefetch_all_thread_cycles](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
