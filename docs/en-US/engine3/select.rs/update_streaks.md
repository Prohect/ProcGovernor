# update_streaks function (engine3/select.rs)

Advances the hysteresis streak map for ONE `(pid, pool)` candidate set. A streak counts how many consecutive loops a thread has been above the entry threshold (or, once it has a streak, how long it has stayed above the keep threshold). Thresholds are computed relative to the maximum delta in the set, which makes the hysteresis adaptive to the workload instead of absolute.

## Syntax

```rust
pub fn update_streaks(streaks: &mut HashMap<u32, u8>, deltas: &[(u32, u64)], hyst: &Hysteresis)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `streaks` | `&mut HashMap<u32, u8>` | The streak map for this `(pid, pool)` pair, keyed by tid, bounded at 254. |
| `deltas` | `&[(u32, u64)]` | This loop's `(tid, cycle_delta)` for the candidate set. |
| `hyst` | `&Hysteresis` | The **effective** hysteresis (per-pool override else global default). |

## Return value

This function returns `()`. The `streaks` map is mutated in place.

## Remarks

### Algorithm

1. `max` = the highest delta in the set; `0` if empty.
2. If `max == 0`, reset **every** streak in this map to 0 and return. A zero-delta set means the whole pool idled this loop, so nothing should carry a streak forward.
3. `entry_min = max * hyst.entry`, `keep_min = max * hyst.keep`.
4. For each `(tid, delta)`:
   - If the thread already has a streak `> 0`: reset to 0 if `delta < keep_min`, else increment (bounded at 254).
   - Else (no streak): start a streak of 1 if `delta >= entry_min`.

### The v2 bug it fixes

v2's `update_active_streaks` reset the streaks of **all** processes when any one process produced zero cycle deltas, because all processes shared a single `active_streak` dict. v3 fixes that by construction: each `(pid, pool)` owns its own `streaks` map, so `update_streaks` only ever touches the map it was given. When process A idles (`max == 0`), only A's streaks reset; process B's streaks are untouched. The `zero_delta_reset_is_scoped_to_its_own_map` test pins this down.

### Why per-pool override governs here too

The effective `hyst` is passed in, so a per-pool `entry`/`keep`/`streak` override affects accumulation (`entry_min`/`keep_min`) just as it does selection. This is deliberate: an override that only changed selection but not streak accumulation would let a thread accumulate a streak at the global threshold and then be admitted at a tougher pool threshold, or vice versa. The `per_pool_override_governs_streak_accumulation` test checks that override entry `0.90` rejects a delta that the global `0.42` would have admitted.

### Interaction with select_top

`update_streaks` and `select_top` are called with the same `deltas` and `hyst`, and they must agree on the keep boundary. This is what makes `placed_thread_below_keep_drops` work: `update_streaks` zeroes the streak of any thread below `keep_min`, so `select_top`'s promote-pass (which has no keep check of its own) cannot re-admit it via the streak requirement.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` (per pool and per ideal) |
| **Callees** | None |
| **Dependencies** | [Hysteresis](../../config3/mod.rs/Hysteresis.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Consumes the streak | [select_top](select_top.md) |
| Per-pid ownership | [PidState::streaks](../stats.rs/PidState.md) |
| v2 counterpart | [update_active_streaks](../../scheduler.rs/PrimeThreadScheduler.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
