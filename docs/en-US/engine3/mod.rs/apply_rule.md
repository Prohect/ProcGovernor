# apply_rule function (engine3/mod.rs)

The per-pid v3 enforcement entry, called once per matched process per loop from `main.rs`. It runs one rule's thread-level work for one process: prefetch cycle counters, then for each pool in declaration order select -> place -> actuate, then apply ideal hints, then demote whatever fell out of every pool's selection, and finally commit the measurements. It is the orchestration glue that turns the pure `select` decisions into Windows calls through `actuate`.

## Syntax

```rust
#[allow(clippy::too_many_arguments)]
pub fn apply_rule(
    pid: u32,
    name: &str,
    rule: &Rule3,
    runtime: &Runtime3,
    ledger: &CoreLedger,
    engine: &mut Engine,
    threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    result: &mut ApplyConfigResult,
)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process id. |
| `name` | `&str` | Process display name, used in log lines and module resolution. |
| `rule` | `&Rule3` | The rule matched by `Runtime3::rule_for`. |
| `runtime` | `&Runtime3` | The engine runtime holding `hyst` and `topo` (the mask-filtered core set uses `topo.cores`). |
| `ledger` | `&CoreLedger` | This loop's core ownership map, used to compute each pool's free cores. |
| `engine` | `&mut Engine` | The per-(pid, tid) runtime state: handles, cycles, streaks, placements. |
| `threads_map` | `&HashMap<u32, SYSTEM_THREAD_INFORMATION>` | This loop's thread snapshot for the process. |
| `dry_run` | `bool` | If true, decisions are applied mentally only (no Windows calls; keep-pass is still zero-syscall). |
| `result` | `&mut ApplyConfigResult` | Accumulator for logged errors/warnings. |

## Return value

This function returns `()`. Effects are observed in `engine` (state), in the OS (pins, priorities, ideals), and in `result`.

## Remarks

The function is the stateful side of the decide/do split. It is documented here in phases.

### Prefetch and measure

- `engine.set_alive(pid)` marks the pid alive for this iteration (see [Engine::set_alive](../stats.rs/Engine_set_alive.md)). If `rule.track != 0`, `set_tracking` records the exit-report depth and name.
- `drop_module_cache(pid)` refreshes module resolution once per loop, because modules load and unload over the process lifetime.
- The process's current affinity mask is read via `GetProcessAffinityMask`. Pool cores filtered by this mask: pinning a thread to logicals the process cannot run on would silently confine it to the intersection, so the pool pretends those cores do not exist, exactly as v2's `filter_indices_by_mask`. Mask 0 (query failed) means no filtering.
- `stats::prefetch_cycles` opens handles and queries cycle counters for the worth-measuring threads (top by time delta, capped, plus every placed thread). `stats::measured_deltas` derives per-thread cycle deltas.
- Module strings are resolved only if some pool/ideal `on=` filters on modules (`needs_modules`), skipping the module list walk when not needed.

### The pool loop

For each pool in declaration order:

- `filtered_cpus` is the pool's `cpus` clamped to the process mask. `declared` is the mask-filtered folded core list. `free_idxs` is `ledger.free_cores`: the pool's declared cores minus cores claimed by other pools. If empty, the pool logs a once-per-pool starvation note and skips.
- Each `FreeCore` carries its core index and mask-filtered logicals.
- The effective hysteresis is `pool.hyst.unwrap_or(global)`; the parser already merged global defaults into per-pool overrides.
- Starved tier-2 threads are detected from `state.placed` and the snapshot scheduler state (see below).
- `select::build_candidates` builds the candidate set (live measured threads matching `on`, minus threads placed by earlier pools). `select::pool_n` computes the selection size from `ratio` or the `n` override. `select::update_streaks` advances streaks on the per-(pid,pool) map, and `select::select_top` picks the top-n with hysteresis.
- `select::place` turns the selected tids into tier-1/tier-2 placements; `actuate::apply_pool` pins/boosts/floats them. The placements are folded into `placed_pool` and `selected_all` so later pools and the final demote diff see them.

**Ledger claims are NOT mask-filtered.** They are built from declarations in `build_ledger`, so a process that narrows its own affinity does not donate its declared cores to later pools. The mask only narrows what the pool can actually place on this loop.

**Starved tier-2 detection.** A tier-2 floater shares cores with boosted tier-1 threads at its original priority, so on saturated cores its measured delta collapses purely because of its own placement. Comparing that corrupted delta to `keep_min` ejects the floater, the demote frees it, it measures hot next loop, re-promotes... a 1-loop oscillation (observed live at `ratio=2.7` on 2 cores with 5x100% threads). The snapshot's scheduler state is the only signal separating that from genuine idleness: runnable (Ready/Running/Standby/DeferredReady) means starved-by-placement, Waiting means really idle. `matches!` against `ntkeapi::*` constants works because ntapi's ENUM makes `KTHREAD_STATE` a `u32` alias with module-scope constants.

### The ideal layer

Ideal rules run after pools because they are an independent soft layer (v2 parity) and may deliberately target pool-pinned threads (cs2 hints its main thread's preferred core inside its pinned set). Pool placement state plays no role in ideal candidacy; each ideal rule selects threads by delta with its own streaks and hysteresis and dispatches through `ideal::decide_ideal`/`apply_ideal`.

### Demote and commit

- `select::demote_diff` computes which threads placed last loop are not selected this loop; `actuate::apply_demotes` clears their cpuset and restores original priority. Dead threads are excluded (their handles are gone).
- `stats::commit_stats` moves `cached_*` measurements into `last_*` so the next loop's delta is measured against this loop.

### v2 bug 1 fix, at the enforcement level

`set_alive(pid)` is called per iteration before any pool work, and `reset_alive` (called by the loop) only clears the `alive` flag. This is what scopes liveness per-pid: a process that exits is dropped by `drop_process_by_pid`, while an alive but idle process keeps its streaks/placements intact instead of having them blanket-reset as v2 did.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` (`apply_config`) when the pid is v3-governed |
| **Callees** | [prefetch_cycles](../stats.rs/prefetch_cycles.md), [measured_deltas](../stats.rs/measured_deltas.md), [module_of](../stats.rs/module_of.md), [live_tids](../stats.rs/live_tids.md), [commit_stats](../stats.rs/commit_stats.md), [build_candidates](../select.rs/build_candidates.md), [pool_n](../select.rs/pool_n.md), [update_streaks](../select.rs/update_streaks.md), [select_top](../select.rs/select_top.md), [place](../select.rs/place.md), [demote_diff](../select.rs/demote_diff.md), [`actuate::apply_pool`](../actuate.rs/apply_pool.md), [`actuate::apply_demotes`](../actuate.rs/apply_demotes.md), [`ideal::decide_ideal`](../ideal.rs/decide_ideal.md), [`ideal::apply_ideal`](../ideal.rs/apply_ideal.md) |
| **Dependencies** | [Rule3](Rule3.md), [Runtime3](Runtime3.md), [Engine](../stats.rs/Engine.md), [CoreLedger](../ledger.rs/CoreLedger.md) |
| **Win32 API** | `GetProcessAffinityMask`, `QueryThreadCycleTime` (via prefetch) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Entry point from main | [apply_config](../../main.rs/apply_config.md) |
| Core selection | [select_top](../select.rs/select_top.md) |
| Placement semantics | [place](../select.rs/place.md) |
| Engine state | [Engine](../stats.rs/Engine.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
