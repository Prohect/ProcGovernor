# CoreLedger::free_cores method (engine3/ledger.rs)

Returns a pool's eligible cores: its declared cores minus the cores owned by OTHER `(pid, pool)` pairs. A pool's own claims stay eligible, so re-deciding the same pool next loop is stable.

## Syntax

```rust
pub fn free_cores(&self, declared: &[usize], pid: u32, pool_idx: usize) -> Vec<usize>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `declared` | `&[usize]` | The pool's declared topology core indices (affinity-mask-filtered on the apply path). |
| `pid` | `u32` | The process ID of the querying pool. |
| `pool_idx` | `usize` | The pool's index within its rule. |

## Return value

The subset of `declared` that the pool is eligible to use this loop, preserving declaration order.

## Remarks

### The filter

A core is eligible when its owner in `self.owner` is `None` (unclaimed) or is `Some((p, i))` with `p == pid && i == pool_idx` (the pool's own claim). Any core owned by a different pid or a different pool index - including another pool of the same pid - is excluded.

### Why a pool's own claims stay eligible

The pool's placement this loop claims some of its declared cores. On the next loop, re-deciding the same pool must see those same cores as available, otherwise the pool would shrink its own tier-1 footprint each loop and drift. Keeping self-claims eligible makes the re-decision stable.

### Cross-pool exclusion

This is where the "two pools never carve the same physical core" invariant is enforced. Whether two pools overlap on CPU sets, belong to the same process, or belong to different processes, only one of them can own a given core; the other sees it as ineligible.

### Empty result

An empty result means the pool has no free cores. The caller ([engine3::apply_rule](../mod.rs/README.md)) logs a starved message once per pool and does nothing that loop. This is by design: a pool that fully overlaps an earlier exclusive pool gets nothing.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ledger` (`src/engine3/ledger.rs`) |
| **Caller** | [engine3::apply_rule](../mod.rs/README.md) |
| **Callees** | None (pure read of `owner`) |
| **Types** | [CoreLedger](CoreLedger.md) |

## See Also

| Topic | Link |
|-------|------|
| Constructor | [build](CoreLedger_build.md) |
| Registry struct | [CoreLedger](CoreLedger.md) |
| Logical-to-core folding | [cores_of_pool](cores_of_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
