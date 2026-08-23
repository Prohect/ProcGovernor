# parse_on function (config3/mod.rs)

Parses an `on=` value into an ordered list of module-prefix filters, each optionally carrying a per-module thread priority via a `!prio` suffix.

## Syntax

```rust
fn parse_on(value: &str) -> Result<Vec<(String, Option<ThreadPriority>)>, String>
```

## Parameters

`value: &str`

The comma-separated `on=` list, e.g. `render.dll, nvwgf2umx.dll!highest`.

## Return value

`Result<Vec<(String, Option<ThreadPriority>)>, String>`:

- `Ok(pairs)` where each pair is a lowercased module prefix and an optional `ThreadPriority`.
- `Err(msg)` when there is an empty prefix, an empty `!prio`-only item, or an unknown priority.

## Remarks

### Why prefixes are lowercased

Process/module matching elsewhere in ProcGovernor is case-insensitive (Windows filenames are case-insensitive). Lowercasing at parse time makes the stored list directly comparable with the lowercased start-module string that is read from the live process, so caching and matching never have to redo the fold on each loop.

### The `!prio` suffix

`module.dll!highest` means "only threads whose start module is `module.dll`, and boost them to `highest`". This per-module priority overrides the pool's `prio` policy for threads matched by that module (DESIGN_V3.md 3.1: "`!prio` on a matched module wins"). It is what lets render and engine threads within one pool carry different boosts.

### Empty on= is rejected

`on=` with no items is an error, not "match nothing". The design intent is that a missing `on` key means "any thread"; an explicitly empty `on=` is almost certainly a typo, so it is flagged. The priority token is parsed with `parse_prio` so an unknown `!prio` is a hard error rather than silently degrading to `None`.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_policy_kv](parse_policy_kv.md) |
| Uses | [parse_prio](parse_prio.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Shared policy key parser | [parse_policy_kv](parse_policy_kv.md) |
| Strict priority parsing | [parse_prio](parse_prio.md) |
| Pool owner | [Pool](Pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
