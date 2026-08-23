# prio_desc function (engine3/actuate.rs)

Builds a human-readable description of the intended priority target for dry-run lines, without performing any syscall to read the thread's current priority.

## Syntax

```rust
fn prio_desc(pool: &Pool, on_match: Option<Option<ThreadPriority>>) -> String
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pool` | `&Pool` | The pool's configuration, including its `prio` policy. |
| `on_match` | `Option<Option<ThreadPriority>>` | The outcome of [select::matched_on](../select.rs/matched_on.md) for the thread's module: `Some(Some(p))` when a matched rule carries a `!prio` override, `Some(None)` when a matched rule has no override, `None` when no rule matched. |

## Return value

A `String` describing the priority target: the explicit `!prio` priority, or a label derived from the pool's `prio` policy.

## Remarks

### Why no read syscall

A dry-run pass must stay free of even read syscalls on the actuation path, so it cannot call `GetThreadPriority` to describe the current state. Instead this helper renders the *intended* target from the configuration. It is only used for dry-run log lines; the real apply path computes the actual target separately.

### Precedence

When `on_match` is `Some(Some(p))`, the matched module's `!prio` override wins (design: "!prio wins") and its priority string is returned. Otherwise the pool's own policy is rendered:

| Pool `prio` | Rendered string |
|-------------|-----------------|
| `Boost1` | `boost1` |
| `None` | `untouched` |
| `Explicit(p)` | `p.as_str()` |

A matched rule with no override (`Some(None)`) falls through to the pool policy, matching [select::tier1_prio](../select.rs/tier1_prio.md) behavior where a `!prio` is the only thing that overrides the pool.

## Requirements

| | |
|---|---|
| **Module** | `engine3::actuate` (`src/engine3/actuate.rs`) |
| **Caller** | [apply_pool](apply_pool.md) |
| **Callees** | `ThreadPriority::as_str` ([priority](../../priority.rs/README.md)) |
| **Types** | [Pool](../../config3/mod.rs/Pool.md), [PrioPolicy](../../config3/mod.rs/PrioPolicy.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |

## See Also

| Topic | Link |
|-------|------|
| Placement application | [apply_pool](apply_pool.md) |
| Module matcher | [select::matched_on](../select.rs/matched_on.md) |
| Tier-1 priority decision | [select::tier1_prio](../select.rs/tier1_prio.md) |
| Priority policy enum | [PrioPolicy](../../config3/mod.rs/PrioPolicy.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
