# PrioPolicy enum (config3/mod.rs)

Describes the tier-1 priority policy applied to threads placed into a pool. A pool's threads are priority-boosted by the pool it belongs to, but the application degree is configurable per pool.

## Syntax

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrioPolicy {
    Boost1,
    None,
    Explicit(ThreadPriority),
}
```

## Variants

| Variant | Description |
|---------|-------------|
| `Boost1` | Default: boost the thread's original priority by one level. |
| `None` | Leave the thread's priority untouched. |
| `Explicit(ThreadPriority)` | Force an explicit thread priority level (e.g. `TimeCritical`). |

## Remarks

### Only tier-1 threads carry the boost

Per DESIGN_V3.md section 3, the `prio` policy governs tier-1 threads only: those pinned to `span` logical cpus in the pool's deal sequence. Tier-2 floater threads (the overflow when `ratio` has a fractional part, or when the global core ledger starves the pool) retain their original priority. The rationale is that leaving tier-2 untouched makes tier-2 automatically "slightly lower" whenever tier-1 is boosted, so the priority ordering between the two tiers is self-maintained without a second policy knob.

### How the parser picks the variant

The `parse_pool` body key `prio` accepts the literal keywords `boost1` and `none` explicitly; any other token is routed through `parse_prio` with `ThreadPriority::from_str`. A recognized thread priority becomes `Explicit`. The strictness of `parse_prio` matters here: `ThreadPriority::from_str` maps anything unknown to `None`, so without the explicit "was that really 'none'?" check a typo like `prio=whatever` would silently become `None`. The parser turns it into a hard error instead - see [parse_prio](parse_prio.md).

### Default is Boost1

A pool with no `prio` key defaults to `Boost1`, which mirrors v2's default behavior of nudging placed threads up one priority level. This is what makes a migrated `ratio=1` pool still actively isolate rather than only pin.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Variant data type | [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Set by | [parse_pool](parse_pool.md) |
| Consumed by | [Pool](Pool.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Owning pool | [Pool](Pool.md) |
| Strict priority parsing | [parse_prio](parse_prio.md) |
| Thread priority enum | [ThreadPriority](../../priority.rs/ThreadPriority.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
