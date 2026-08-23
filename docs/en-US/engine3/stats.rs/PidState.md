# PidState struct (engine3/stats.rs)

Per-process engine state: liveness, tracking configuration, thread state, current placements, hysteresis streaks, ideal assignments, and a starvation-log dedup set. One `PidState` per pid in `Engine::pids`, created lazily on first sight and removed on process exit.

## Syntax

```rust
#[derive(Debug)]
pub struct PidState {
    pub alive: bool,
    pub name: String,
    pub track: u32,
    pub threads: HashMap<u32, TidState>,
    pub placed: HashMap<u32, Placed>,
    pub streaks: HashMap<usize, HashMap<u32, u8>>,
    pub ideal_assigned: HashMap<usize, HashMap<u32, IdealAssign>>,
    pub ideal_streaks: HashMap<usize, HashMap<u32, u8>>,
    starved_logged: HashSet<usize>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `alive` | `bool` | Whether the pid was applied in the current loop. Set by `set_alive`/`touch_alive`, cleared by `reset_alive`. |
| `name` | `String` | Process display name, for logs and the track report. |
| `track` | `u32` | Non-zero means log the top `track` threads by cycles on exit. |
| `threads` | `HashMap<u32, TidState>` | Per-thread handles and measurements. |
| `placed` | `HashMap<u32, Placed>` | tid -> current applied placement (only after a successful pin). |
| `streaks` | `HashMap<usize, HashMap<u32, u8>>` | Hysteresis streaks per pool index, keyed by tid. |
| `ideal_assigned` | `HashMap<usize, HashMap<u32, IdealAssign>>` | Applied ideal hints per ideal-rule index (design 4). |
| `ideal_streaks` | `HashMap<usize, HashMap<u32, u8>>` | Hysteresis streaks per ideal-rule index, same scoping as pools. |
| `starved_logged` | `HashSet<usize>` | Pool indices for which "found zero free cores" was already logged; cleared on reload. |

## Remarks

### The (pid, pool) scoping fix

`streaks` is keyed first by pool index, then by tid -- it is owned by a single `(pid, pool)` pair. This is the v2 bug 1 fix (design 1.1): v2's shared streak dict reset every process's streaks when one process had zero deltas, because the dict was process-global. Here, `update_streaks` receives one `(pid, pool)` map, so an idle process (or pool) cannot disturb any other. `ideal_streaks` mirrors the same scoping for the ideal layer.

### Placed vs ideal_assigned

`placed` records pool pins (hard CPU-set restriction) that were actually applied. `ideal_assigned` records dispatcher hints (`SetThreadIdealProcessorEx`, a soft nudge), which are independent: an ideal hint may deliberately target a pool-pinned thread (e.g. cs2 hints its main thread's preferred core inside its pinned set). The two maps are separate because a hint does not change the pin.

### Tear-down

Dead threads are pruned in `prefetch_cycles` (handles dropped, placements/streaks forgotten). Dead processes are removed by `drop_process_by_pid`, which also drops the module cache and prints the `track=N` report.

## Methods

### log_starved_once

```rust
pub fn log_starved_once(&mut self, pid: u32, pool_idx: usize, name: &str, declared: usize)
```

Logs that a pool found zero free cores, **once per pool**, until the next config reload resets the engine. `starved_logged.insert(pool_idx)` dedupes: on `true`, the message is emitted. The message lists the declared core count and the reason (claimed by earlier pools or excluded by affinity), and says the pool is skipped.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule` (creation, mutation), `prefetch_cycles` |
| **Dependencies** | [TidState](TidState.md), [Placed](Placed.md), [IdealAssign](../ideal.rs/IdealAssign.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Owned by | [Engine](Engine.md) |
| Per-thread state | [TidState](TidState.md) |
| Placed placement | [Placed](Placed.md) |
| Streak update | [update_streaks](../select.rs/update_streaks.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
