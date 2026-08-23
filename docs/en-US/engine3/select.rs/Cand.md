# Cand struct (engine3/select.rs)

One measured thread inside a pool's candidate set. It is the input datum for `select_top`: the pool looks only at `Cand`s, never at the raw snapshot. Carrying the delta, the keep-pass eligibility, and the starvation flag together keeps the two-pass selection self-contained.

## Syntax

```rust
#[derive(Debug, Clone, Copy)]
pub struct Cand {
    pub tid: u32,
    pub delta: u64,
    pub placed: bool,
    pub starved: bool,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `tid` | `u32` | Thread id. |
| `delta` | `u64` | Cycle delta since the previous loop, the ranking metric. |
| `placed` | `bool` | Already placed by **this** pool (keep-pass eligibility). Threads placed by earlier pools of the same process never reach this struct (design 3.2 rule 1), so `placed` unambiguously means "ours". |
| `starved` | `bool` | Placed in tier 2 AND sampled in a runnable scheduler state (Ready/Running/Standby/DeferredReady) instead of Waiting. See Remarks. |

## Remarks

### Why `placed` is unambiguous

`build_candidates` filters out any thread already owned by an earlier pool before constructing a `Cand`. So a `Cand` with `placed == true` is guaranteed to be a thread this pool pinned in a previous loop, not a thread some other pool owns. That is the design 3.2 rule 1 guarantee and it is what makes the keep-pass safe: "retain what I placed" cannot accidentally retain another pool's thread.

### Why `starved` exists

A tier-2 floater shares cores with the pool's BOOSTED tier-1 threads at its original priority. On saturated cores its measured delta collapses purely because of its own placement. Comparing that corrupted delta against `keep_min` ejects the floater, the demote frees it, it measures hot again next loop, gets re-promoted... a 1-loop promote/demote oscillation. This was observed live: `ratio=2.7` on 2 cores with 5x100% threads thrashed every single loop, even at `keep=0.02`.

The scheduler state is the only available signal separating placement-induced starvation (Ready) from genuine idleness (Waiting), so the keep-pass trusts it for tier-2 placed threads. Tier-1 threads cannot starve this way (boosted, at most `k` per core), so their below-keep delta stays authoritative. `mod.rs` fills this flag from the loop's own thread snapshot, so no extra syscalls are spent.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Produced by** | `build_candidates` |
| **Consumed by** | `select_top` |
| **Dependencies** | [Tier](Tier.md) (the `starved` flag is set only for tier-2 placements) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Race-built from | [build_candidates](build_candidates.md) |
| Selection | [select_top](select_top.md) |
| Starvation detection | [engine3::apply_rule](../mod.rs/apply_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
