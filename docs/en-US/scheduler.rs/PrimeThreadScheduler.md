# PrimeThreadScheduler struct (scheduler.rs)

The v2 prime-thread scheduling engine. Maintains per-process, per-thread statistics and implements hysteresis-based thread selection to identify and promote the most CPU-active threads ("prime threads") to dedicated processor cores. The hysteresis mechanism prevents thrashing by requiring threads to sustain activity above an entry threshold before promotion, and allowing them to remain promoted as long as they stay above a lower keep threshold.

This is the v2 implementation; it is superseded by the new v3 `engine3` module. The v3 selection and hysteresis logic lives in [engine3 select](../engine3/select.rs/README.md) and [engine3 stats](../engine3/stats.rs/README.md), and it fixes at least one history-sensitive bug described under [update_active_streaks](#update_active_streaks). The v2 scheduler stays in the codebase for compatibility and its `track=N` exit report.

## Syntax

```rust
#[derive(Debug)]
pub struct PrimeThreadScheduler {
    pub pid_to_process_stats: HashMap<u32, ProcessStats>,
    pub constants: ConfigConstants,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `pid_to_process_stats` | `HashMap<u32, ProcessStats>` | Map from process ID to [ProcessStats](ProcessStats.md), tracking per-process thread statistics, liveness state, and debug configuration. Entries are created on first access and removed when a process exits via [drop_process_by_pid](#drop_process_by_pid). |
| `constants` | `ConfigConstants` | Hysteresis tuning constants sourced from the service configuration: `entry_threshold`, `keep_threshold`, and `min_active_streak`. See [ConfigConstants](../config.rs/ConfigConstants.md). |

## Methods

### new

```rust
pub fn new(constants: ConfigConstants) -> Self
```

Creates a new `PrimeThreadScheduler` with the given hysteresis constants and an empty process stats map.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `constants` | `ConfigConstants` | Hysteresis tuning parameters that control thread promotion/demotion behavior. |

**Return value**

`PrimeThreadScheduler` - A new scheduler instance ready for use.

---

### reset_alive

```rust
pub fn reset_alive(&mut self)
```

Marks all tracked processes as dead by setting `alive = false` on every [ProcessStats](ProcessStats.md) entry. Called at the start of each polling loop iteration. Processes that are still running will be marked alive again via [set_alive](#set_alive) during snapshot processing. Processes that remain dead after the iteration are candidates for cleanup via [drop_process_by_pid](#drop_process_by_pid).

**Known subtlety (WHY this is a design point, not an accident):** `reset_alive` is deliberately a blanket sweep because it runs *before* the snapshot is taken and the scheduler cannot know which processes will appear. It assumes every tracked process is dead until the snapshot proves otherwise. The cost is that if any tracked process is missed in a single snapshot (for example a transient `NtQuerySystemInformation` failure, or a race where a process exits and is re-created with a new PID between iterations), it is treated as exited and dropped, losing all accumulated thread statistics, handles, and cached state. The v3 engine adopts a different alive/touch model; see [engine3 stats](../engine3/stats.rs/README.md).

---

### set_alive

```rust
pub fn set_alive(&mut self, pid: u32)
```

Marks a process as alive for the current iteration. If no [ProcessStats](ProcessStats.md) entry exists for the given PID, one is created with default values.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process identifier to mark as alive. |

---

### set_tracking_info

```rust
pub fn set_tracking_info(&mut self, pid: u32, track_top_x_threads: i32, process_name: String)
```

Sets debug tracking information for a process. When the process exits, if `track_top_x_threads` is non-zero, the top N threads by CPU cycles are logged in a diagnostic report.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process identifier. |
| `track_top_x_threads` | `i32` | Number of top threads to report on process exit. `0` disables tracking. The absolute value is used as the count (so a negative value still reports, using the count). |
| `process_name` | `String` | Display name for the process in log output. |

**Why this exists:** the report is an optional, opt-in diagnostic aid (`track=N` in the config). It is cheap to record but only emitted for processes that opt in, keeping the common-case exit path free of logging overhead. The name is stored lowercase for consistent matching.

---

### get_thread_stats

```rust
#[inline]
pub fn get_thread_stats(&mut self, pid: u32, tid: u32) -> &mut ThreadStats
```

Returns a mutable reference to the [ThreadStats](ThreadStats.md) for the given process and thread. If either the process or thread entry does not exist, it is created with default values.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process identifier. |
| `tid` | `u32` | Thread identifier. |

**Return value**

`&mut ThreadStats` - Mutable reference to the thread's statistics entry.

**Why this is `#[inline]`:** this is the hottest lookup in the polling loop and is called for every observed thread every iteration. Inlining avoids call overhead and lets the compiler fold the entry-or-insert logic.

---

### update_active_streaks

```rust
pub fn update_active_streaks(&mut self, pid: u32, tid_with_delta_cycles: &[(u32, u64)])
```

Updates the `active_streak` counter on each thread based on its delta CPU cycles relative to the maximum across all threads.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process identifier owning the threads. |
| `tid_with_delta_cycles` | `&[(u32, u64)]` | Slice of `(thread_id, delta_cycles)` pairs representing CPU cycle deltas since the last measurement. |

**Remarks**

The streak update algorithm works as follows:

1. Compute `max_cycles` - the highest delta across all threads in the slice.
2. If `max_cycles == 0`, reset **all** streaks to zero and return.
3. For each thread:
   - **If the thread already has a streak > 0:**
     - If `delta < keep_threshold x max_cycles`, reset streak to 0 (thread fell below keep threshold).
     - Otherwise, increment streak by 1, capped at 254.
   - **If the thread has no streak:**
     - If `delta >= entry_threshold x max_cycles`, set streak to 1 (thread entered active zone).

The `entry_threshold` is intentionally higher than `keep_threshold`, creating a hysteresis band that prevents rapid promotion/demotion cycling. The `active_streak` counter must reach `min_active_streak` before a thread qualifies for promotion in [select_top_threads_with_hysteresis](#select_top_threads_with_hysteresis).

**Known cross-process bug (fixed in v3):** in the `max_cycles == 0` early-return branch, the code iterates over **every** process in `pid_to_process_stats` and resets `active_streak` for **every** thread, not just the threads owned by `pid`. Because `max_cycles` is computed only from the supplied slice, a process whose threads all report zero cycle delta in one iteration will wipe the accumulated streak of prime candidates in every other tracked process. This is history-sensitive: a single all-idle process can demote hot threads elsewhere. The v3 engine scopes this reset to the affected process; see [engine3 stats](../engine3/stats.rs/README.md).

**Why hysteresis matters here:** a single hot cycle is not enough evidence to promote a thread - it may be a transient burst. Requiring a streak (and a higher entry threshold than the keep threshold) means the scheduler only locks onto threads that are consistently active, and only releases threads that truly fall out of the working set.

---

### select_top_threads_with_hysteresis

```rust
pub fn select_top_threads_with_hysteresis(
    &mut self,
    pid: u32,
    tid_with_delta_cycles: &mut [(u32, u64, bool)],
    slot_count: usize,
    is_currently_assigned: fn(&ThreadStats) -> bool,
)
```

Selects which threads should receive prime status using a two-pass hysteresis algorithm.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process identifier owning the threads. |
| `tid_with_delta_cycles` | `&mut [(u32, u64, bool)]` | **[in/out]** Mutable slice of `(thread_id, delta_cycles, is_prime)` tuples. The `is_prime` field is set to `true` for threads selected as prime. The caller typically initializes every `is_prime` to `false`. |
| `slot_count` | `usize` | Maximum number of threads that can be promoted to prime status (typically the number of dedicated CPU cores). |
| `is_currently_assigned` | `fn(&ThreadStats) -> bool` | Callback that returns `true` if the thread is currently assigned to a prime resource (e.g., has a non-empty `pinned_cpu_set_ids`). Used by the first pass to identify incumbents. |

**Return value**

This function does not return a value. Results are communicated through the `is_prime` field of each tuple in `tid_with_delta_cycles`.

**Remarks**

The selection proceeds in two passes over the input, which is first sorted in descending order by `delta_cycles`:

| Pass | Purpose | Criteria |
|------|---------|----------|
| **First (retain)** | Keep currently-assigned threads that still qualify | `is_currently_assigned(stats) == true` AND `delta >= keep_threshold x max_cycles` |
| **Second (promote)** | Fill remaining slots with new candidates | `delta >= entry_threshold x max_cycles` AND `active_streak >= min_active_streak` AND thread not already selected |

This two-pass design ensures that incumbent prime threads are not demoted due to minor cycle fluctuations, while new threads must demonstrate sustained high activity before being promoted. The gap between `entry_threshold` and `keep_threshold` is the hysteresis band.

Semantics that follow from the implementation:

- The first pass skips (`continue`s) rather than stopping once `slot_count` is reached, so it scans the whole sorted list but only fills up to `slot_count` slots. It does not reset `is_prime` for threads it leaves unselected, so an `is_prime` that was already `true` before the call remains `true` (and is therefore excluded from the second pass).

- The second pass stops early (`break`) once `slot_count` is reached. A thread is excluded if its TID is `0` (the virtual Idle thread) or if it is already marked `is_prime`.

- The `is_currently_assigned` callback and the `active_streak` guard together implement the Schmitt-trigger behavior: incumbents only need the *lower* keep threshold to stay; new candidates need the *higher* entry threshold plus a sustained streak.

---

### drop_process_by_pid

```rust
pub fn drop_process_by_pid(&mut self, pid: &u32)
```

Removes a process and all of its thread statistics from the scheduler. Closes all cached thread handles, drops the module address cache for the process, and optionally emits a diagnostic report of the top threads.

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `&u32` | Reference to the process identifier to remove. |

**Remarks**

- If `track_top_x_threads != 0` on the [ProcessStats](ProcessStats.md) entry, a report of the top N threads (by `last_cycles`) is logged. The report includes per-thread details: TID, cycle count, start address resolved to module name, kernel time, user time, create time, wait time, priority, base priority, context switches, thread state, and wait reason.
- All [ThreadHandle](../winapi.rs/ThreadHandle.md) instances stored in [ThreadStats](ThreadStats.md) are dropped, which closes their underlying Windows HANDLEs.
- Calls [drop_module_cache](../winapi.rs/drop_module_cache.md) to release the cached module enumeration for this process.
- If the PID is not found in the map, the function returns immediately with no effect.

**Why the exit report exists (and how it is shared):** the top-threads report is the `track=N` diagnostic. It is the only module that needs `last_system_thread_info` to be retained in [ThreadStats](ThreadStats.md), which is why that field is kept even though the rest of the scheduler does not use it. The report formatting helpers, [format_100ns](format_100ns.md) and [format_filetime](format_filetime.md), are `pub(crate)` so that v3 `engine3` can reuse the exact same format for its own `track=N` report.

## Remarks

### Hysteresis model

The scheduler uses a classic hysteresis (Schmitt trigger) pattern to prevent thrashing between prime and non-prime states:

```
     entry_threshold  .....................................
         ^  (higher)  |  <- thread must exceed this to
         |            |      BEGIN earning streak
         |            |
     keep_threshold  ..|..............................
         ^  (lower)     <- thread must stay above this
         |                to KEEP prime status
         +----------------------------------------------
```

The `entry_threshold` is higher than `keep_threshold`. A thread must:

1. Exceed `entry_threshold x max_cycles` to start accumulating an active streak.
2. Maintain its streak for `min_active_streak` iterations to qualify for promotion.
3. Once promoted, it only loses prime status if its cycles drop below `keep_threshold x max_cycles`.

The narrow `keep` band is what absorbs short-lived dips: a prime thread that momentarily underperforms is not fought over immediately, avoiding the cost and churn of repeatedly repinning processor sets.

### Lifecycle

1. **reset_alive** - called at the start of each loop iteration.
2. **set_alive** / **set_tracking_info** - called as each process is found in the snapshot.
3. **update_active_streaks** - called after cycle deltas are computed.
4. **select_top_threads_with_hysteresis** - called to determine prime thread assignments.
5. **drop_process_by_pid** - called for processes that were not marked alive (exited).

## Requirements

| | |
|---|---|
| **Module** | `src/scheduler.rs` |
| **Callers** | Main polling loop in `src/main.rs`, [apply_prime_threads](../apply.rs/apply_prime_threads.md), [apply_prime_threads_select](../apply.rs/apply_prime_threads_select.md) |
| **Callees** | [resolve_address_to_module](../winapi.rs/resolve_address_to_module.md), [drop_module_cache](../winapi.rs/drop_module_cache.md), [log_message](../logging.rs/log_message.md) |
| **Dependencies** | [ConfigConstants](../config.rs/ConfigConstants.md), [ProcessStats](ProcessStats.md), [ThreadStats](ThreadStats.md), [ThreadHandle](../winapi.rs/ThreadHandle.md) |
| **Privileges** | None directly; thread handles used by this scheduler require privileges obtained earlier |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [scheduler.rs](README.md) |
| Per-process statistics | [ProcessStats](ProcessStats.md) |
| Per-thread statistics | [ThreadStats](ThreadStats.md) |
| Ideal processor state | [IdealProcessorState](IdealProcessorState.md) |
| Thread handle RAII wrapper | [ThreadHandle](../winapi.rs/ThreadHandle.md) |
| Prime thread application | [apply_prime_threads](../apply.rs/apply_prime_threads.md) |
| Configuration constants | [ConfigConstants](../config.rs/ConfigConstants.md) |
| v3 successor engine | [engine3 mod](../engine3/mod.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
