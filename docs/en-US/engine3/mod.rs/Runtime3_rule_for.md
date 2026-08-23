# Runtime3::rule_for method (engine3/mod.rs)

Returns the single `Rule3` whose name set contains the given process name. It is the lookup `main.rs` uses to decide whether a process gets engine3 work (pools, ideals, or tracking) this loop.

## Syntax

```rust
pub fn rule_for(&self, name: &str) -> Option<&Rule3>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `name` | `&str` | The process executable name to look up. |

## Return value

`Option<&Rule3>` -- the owning rule if exactly one rule contains `name`, otherwise `None`.

## Remarks

`rule_for` is a linear scan because the rule list is small (a handful of user rules) and because it must preserve declaration order if it ever needs to return a stable winner. The `Any` match does not require the name to be a full path: process names are matched on the image name from the snapshot.

It returns at most one rule by construction. The parser resolves duplicate names across rules last-wins, so a given `name` appears in exactly one rule's `names`. `None` simply means the process is not governed by any v3 rule.

`main.rs` calls this from `apply_config` before dispatching to `apply_rule`: if the rule has no pools, no ideals, and no track, it is a pure process-level rule and the thread path is skipped entirely.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` (`apply_config`), tests |
| **Dependencies** | [Runtime3](Runtime3.md), [Rule3](Rule3.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Runtime3](Runtime3.md) |
| Rule returned | [Rule3](Rule3.md) |
| Consumer | [apply_rule](apply_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
