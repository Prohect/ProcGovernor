# matched_on function (engine3/select.rs)

Returns the first `on=` filter item that matches a module string, together with its optional `!prio`. A pool can attach a per-module priority override to an `on` entry (`engine.dll!above normal`); when a thread's module matches that entry, the override wins over the pool's own prio policy for tier 1.

## Syntax

```rust
pub fn matched_on(on: &[(String, Option<ThreadPriority>)], module: &str) -> Option<Option<ThreadPriority>>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `on` | `&[(String, Option<ThreadPriority>)]` | The pool's `on=` filter list (`prefix`, optional `!prio`). |
| `module` | `&str` | The thread's lowercased `name.dll+0xOFFSET` module string. |

## Return value

`Option<Option<ThreadPriority>>` -- `Some(Some(p))` if the thread matched an `on` entry with an explicit `!prio`; `Some(None)` if it matched an `on` entry with no `!prio`; `None` if it matched no `on` entry at all.

## Remarks

The two-layer `Option` is the source of the "matches but no override" vs "no match" distinction. `tier1_prio` uses it like this:

- `Some(Some(p))` -- module `!prio` overrides the pool policy (design 3: `!prio` wins).
- `Some(None)` -- module matched, but no `!prio`; fall through to the pool's `prio` policy.
- `None` -- module did not match any filter; fall through to the pool's `prio` policy.

`Some(None)` and `None` both eventually resolve to the pool policy, but they are kept distinct so callers can distinguish "an `on` filter exists but this thread isn't in it" from "no `on` filter applies here at all". That distinction matters because a module-matched thread with a `!prio` must ignore the pool policy even when the policy is an explicit priority.

Prefix matching (not exact) matches `on` entries: `engine.dll` matches `engine.dll`, `engine2.dll`, and any deeper offset suffix. The module name always comes first in the resolved address string, so a prefix is unambiguous.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/select.rs` |
| **Callers** | `engine3::apply_rule` (via `actuate::apply_pool`), `tier1_prio` |
| **Callees** | None |
| **Dependencies** | [ThreadPriority](../../priority.rs/ThreadPriority.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [select.rs](README.md) |
| Consumed by | [tier1_prio](tier1_prio.md) |
| Filter that uses prefixes | [build_candidates](build_candidates.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
