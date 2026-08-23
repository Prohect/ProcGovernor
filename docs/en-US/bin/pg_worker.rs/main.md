# main function (bin/pg_worker.rs)

Entry point of the `pg_worker` diagnostic binary.

## Syntax

```rust
fn main()
```

## Return value

None - the process exits after `-run` elapses, after joining all workers.

## Remarks

`main` orchestrates the whole diagnostic: parse arguments, raise the timer resolution, spawn worker threads, then run a reporter loop that opens a handle to each worker thread and prints the scheduler state the OS actually applied to it.

### Phase 1 - Argument parsing

Calls [`parse_args`](parse_args.md) to get an [`Args`](Args.md). A malformed spec exits with code 2 (see `parse_args`).

### Phase 2 - Timer resolution

Raises the system timer resolution to 0.5 ms via `NtSetTimerResolution(5000, 1, &mut current_res)`. Without it, the sub-10 ms sleeps in [`worker_main`](worker_main.md) would round up to the 15.6 ms default tick, inflating the effective duty ratio (a 50%-duty thread would run ~40% hot), which would muddy the governor's entry/keep threshold math. The previous resolution and NT status are printed so the harness can verify the timer was actually changed.

### Phase 3 - Startup banner

Prints the pid, the thread count, and the process/system affinity masks. The affinity mask matters because the pool CPU sets in the test configs are filtered by **this** mask in the governor; recording it once at start means the log shows exactly what the set was when the pool was built.

### Phase 4 - Spawn workers

Leaks the [`Slot`](Slot.md) slice via `Box::leak` so each worker gets a plain `&'static [Slot]` with no `Arc`/lock on the hot path, then spawns one thread per duty entry. The leak is safe because this is a short-lived diagnostic process that exits after `-run`, or is killed by the harness. After spawning, `main` polls up to 5 s for every worker to register its `tid` (bounded, so a spawn failure cannot hang the harness), ensuring the first report line is complete.

### Phase 5 - Reporter loop

The reporter runs on the main thread and, per report interval (`-report`, default 2000 ms):

1. **Flip check** - once `-flip` seconds have elapsed, it rewrites each slot's `duty` to a rotated assignment: slot `i` takes `duties[(i + n/2) % n]`. This swaps every hot thread with a cold one for symmetric specs - the strongest possible placement-change signal, exercising the governor's demote/re-promote path.
2. **Handle per thread** - `OpenThread(THREAD_QUERY_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION, false, tid)` is called once and cached in `handles[i]`; reopening every tick would drown the report in open/close syscalls. Own-process threads open fine without elevation.
3. **Query per thread** - reads thread priority (via `GetThreadPriority` and [`ThreadPriority::from_win_const`](../../priority.rs/ThreadPriority.md)), the selected CPU sets (via [`selected_cpusets`](selected_cpusets.md)), the ideal processor flat index (via [`ideal_flat_index`](ideal_flat_index.md) and the prebuilt `group_and_indices` map), the worker's own current-CPU sample, and the cycle delta (via `QueryThreadCycleTime`, differenced against the previous tick).
4. **Print** - emits one aligned line per thread: `tid, duty, prio(raw/name), cpuset, ideal, cur, dcycles`.

The loop ends when `run_until` passes or, if `-run` was omitted, runs until the harness kills the process. Finally it joins every worker thread and prints an exit line.

### `handle` being a `HANDLE` to the thread

The reporter holds a Windows `HANDLE` to each worker thread obtained by opening that thread by its `tid`. It is *not* the current thread handle: it points at the worker threads, so their priority, CPU-set pin, ideal processor, and cycle counts can be queried as the *governor changed them*. This is the only way to observe what a separate governor applied to a freshly-spawned set of live threads.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | Rust runtime (`fn main`) |
| **Callees** | [`parse_args`](parse_args.md), [`worker_main`](worker_main.md), [`selected_cpusets`](selected_cpusets.md), [`ideal_flat_index`](ideal_flat_index.md), [`burn`](burn.md), [`ts`](ts.md) |
| **Win32 API** | `NtSetTimerResolution`, `GetProcessAffinityMask`, `GetCurrentProcess`, `OpenThread`, `GetThreadPriority`, `GetThreadSelectedCpuSets`, `GetThreadIdealProcessorEx`, `QueryThreadCycleTime` |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README.md](README.md) |
| Worker loop | [worker_main](worker_main.md) |
| CPU-set rendering | [selected_cpusets](selected_cpusets.md) |
| Ideal processor mapping | [ideal_flat_index](ideal_flat_index.md) |
| Thread priority enum | [ThreadPriority](../../priority.rs/ThreadPriority.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
