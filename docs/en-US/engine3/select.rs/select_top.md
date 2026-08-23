# select_top function (engine3/select.rs)

Top-n hysteresis selection. It ranks the candidate set by delta cycles descending and fills the slot budget in a keep-pass first, then a promote-pass. The two passes are the hysteresis: incumbents survive minor fluctuations (keep threshold, no streak needed), while newcomers must demonstrate sustained activity (entry threshold AND a minimum streak).

## Syntax

```rust
pub fn select_top(cands: &mut [Cand], streaks: &HashMap<u32, u8>, slots: usize, hyst: &Hysteresis) -> Vec<u32>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `cands` | `&mut [Cand]` | The pool's candidate set. **\[in/out\]**: sorted in place (unstable) by delta descending; the order of the returned selection follows this sort. |
| `streaks` | `&HashMap<u32, u8>` | The streak map for this `(pid, pool)`. |
| `slots` | `usize` | The selection budget (typically `pool_n`). |
| `hyst` | `&Hysteresis` | Effective hysteresis thresholds. |

## Return value

`Vec<u32>` -- the selected tids, in delta-descending order, at most `slots`.

## Remarks

### The two passes

The candidate list is sorted descending by delta. Then:

1. **Keep-pass** -- iterate the sorted list and keep `c.placed` threads that still meet `delta >= keep_min` OR are `starved`. This prevents thrash on minor fluctuations: a thread already pinned by this pool stays pinned even if its delta is below the entry threshold, as long as it is above the keep threshold.
2. **Promote-pass** -- fill the remaining slots with threads that are not `tid 0`, not already chosen, and satisfy `delta >= entry_min` AND `streaks[tid] >= hyst.streak`. The streak gate blocks briefly-active threads that spiked one loop and would immediately be pinned.

### `tid 0` guard

tid 0 is the system idle thread and can never be a real candidate, so it is skipped in the promote-pass. The guard costs nothing and maintains parity with v2.

### The starved exemption

The `starved` flag on a placed tier-2 thread overrides the keep threshold: `c.placed && (c.delta >= keep_min || c.starved)`. This is the design 3.1 fix for the live promote/demote oscillation at `ratio=2.7` on 2 cores. A starved floater is runnable but its delta collapsed due to its own placement, so demoting it would make it hot again next loop. It stays sticky until it is sampled Waiting (genuinely idle). Tier-1 threads are never exempted because they cannot starve this way (boosted, at most `k` per core).

### A deliberate invariant

`select_top`'s promote-pass has **no** keep check. It relies on the composition guarantee from `update_streaks`: a thread below `keep_min` had its streak zeroed, so it fails `streaks[tid] >= hyst.streak` even if `delta >= entry_min`. That invariant is what makes `placed_thread_below_keep_drops` deterministic and is pinned by that test.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` (per pool and per ideal), `actuate` |
| **Callees** | None |
| **Dependencies** | [Cand](Cand.md), [Hysteresis](../../config3/mod.rs/Hysteresis.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Feeds streaks into | [update_streaks](update_streaks.md) |
| Consumes the selection | [place](place.md) |
| v2 equivalent | [select_top_threads_with_hysteresis](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
