# commit_stats function (engine3/stats.rs)

Promotes the loop's cached measurements into the committed `last_*` fields. It is the v2 `update_thread_stats` equivalent, run once at the end of `apply_rule` so the next loop's delta is measured against this loop's values.

## Syntax

```rust
pub fn commit_stats(state: &mut PidState)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `state` | `&mut PidState` | The per-process state whose thread counters are committed. |

## Return value

This function returns `()`. Effects are in `state.threads[*].last_cycles` / `.last_total_time`.

## Remarks

For every `TidState`:

- If `cached_cycles > 0`, copy it into `last_cycles` and zero `cached_cycles`.
- If `cached_total_time > 0`, copy it into `last_total_time` and zero `cached_total_time`.

The `> 0` guard does two things. First, it avoids committing a zero measurement that came from a *failed* `QueryThreadCycleTime` (the cache stays 0, so the last value is preserved rather than overwritten with a spurious zero). Second, it means a thread that truly measured 0 cycles this loop keeps its previous `last_cycles`, which is harmless because the cycle counter is cumulative and monotonic -- the next successful measurement still yields the correct delta (`current_total - last_committed`).

### The no-op / zero work efficiency note

The function always iterates every thread, even those that were not measured this loop. That is the intended cost of keeping the bookkeeping simple: the per-loop thread count is small (the prefetch cap), and the write is two conditional copies.

### Why commit and not compute delta directly

`measured_deltas` computes `cached_cycles - last_cycles`. The separation of "measure" and "commit" is what makes the delta well-defined: it is always "newly measured total minus the total the previous loop committed", never "two independent queries reordered". This ordering is preserved by `apply_rule` (prefetch -> select -> place -> actuate -> commit).

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule` |
| **Callees** | None |
| **Dependencies** | [PidState](PidState.md), [TidState](TidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Feeds it | [prefetch_cycles](prefetch_cycles.md) |
| Reads the cache | [measured_deltas](measured_deltas.md) |
| v2 equivalent | [update_thread_stats](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
