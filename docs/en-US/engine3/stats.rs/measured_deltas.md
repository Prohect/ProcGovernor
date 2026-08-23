# measured_deltas function (engine3/stats.rs)

Derives per-thread cycle deltas from the measurement cache. It is the value the selector ranks on: for every thread measured this loop, the difference between its current cycle count and the count committed last loop.

## Syntax

```rust
pub fn measured_deltas(state: &PidState) -> Vec<(u32, u64)>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `state` | `&PidState` | The per-process state holding `threads` with cached and last cycle counts. |

## Return value

`Vec<(u32, u64)>` -- `(tid, delta)` for every thread with a positive cached cycle count this loop. Unmeasured threads (cache 0) are excluded.

## Remarks

For each `(tid, ts)` in `state.threads`:

- If `ts.cached_cycles > 0`, yield `(tid, ts.cached_cycles.saturating_sub(ts.last_cycles))`.
- Otherwise yield nothing.

`saturating_sub` is used because the cycle counter can be read non-monotonically across a refresh window (e.g. a thread's counter can theoretically regress between a failed query and a later one, or a counter reset on a processor change). Saturating to 0 keeps the math well-defined instead of wrapping to a huge number.

### The cached/last pipeline

The delta is `cached_cycles` (measured this loop by `prefetch_cycles`) minus `last_cycles` (committed last loop by `commit_stats`). On a thread's first measurement `last_cycles == 0`, so the delta is the total cycle count since the thread started -- not a true inter-loop delta, but the relative ranking across threads is still meaningful (v2 parity).

### Which threads appear

Only threads with a positive cached cycle count are returned. A thread that failed `QueryThreadCycleTime` this loop has cache 0 and is simply absent, so it cannot be selected. A placed thread that is included in the prefetch `picked` set is measured and appears; a placed thread that fell out of the top time-delta set is still measured because prefetch always appends placed threads, so it can still be keep-passed on real numbers.

`apply_rule` consumes this with `deltas.iter().copied().collect()` for the `delta_of` map and wraps each `(tid, delta)` with a module string for the candidate builder.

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
| Measures into the cache | [prefetch_cycles](prefetch_cycles.md) |
| Commits the baseline | [commit_stats](commit_stats.md) |
| Consumes the deltas | [build_candidates](../select.rs/build_candidates.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
