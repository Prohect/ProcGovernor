# PolicyCommon::require_cpus method (config3/mod.rs)

Enforces the mandatory `cpus` key for a pool or ideal rule, and rejects a cpu set that resolved to empty. It returns the resolved set as a owned vector, or pushes a hard error and returns `None`.

## Syntax

```rust
fn require_cpus(&self, kind: &str, line_no: usize, cfg: &mut Config) -> Option<Vec<u32>>
```

## Parameters

`kind: &str`

The label used in the error message, e.g. `"prime+="` or `"ideal+="`, so the error names whichever policy body was malformed.

`line_no: usize`

The source line number used in the error message.

`cfg: &mut Config`

The shared diagnostics buffer; a hard error is pushed to `cfg.errors`.

## Return value

`Option<Vec<u32>>`:

- `Some(cpus)` if a non-empty set was present.
- `None` if `cpus` was absent, or if it resolved to an empty set.

## Remarks

### Why it is a hard error, not a warning

A pool or ideal rule without a non-empty `cpus` cannot possibly place anything, and v2's failure mode of silently doing nothing is exactly what v3 forbids. Both the missing-key case and the empty-set case are fatal: the config is invalid until they are fixed.

### The empty-set case is a validation detail

`cpus` may be present in the source yet evaluate to an empty set at load time - for example `cpus=pcores-(0-7)` where the subtraction removes every cpu. Because cpu specs are evaluated eagerly against the machine topology, this is detectable at parse time, so the parser flags it instead of letting the engine discover a no-op pool later.

### Why an owned `Vec<u32>` is returned

The resolved list is cloned out of the collector so the finalized `Pool`/`IdealRule` can own it. This is a small copy per body, acceptable because the alternative (borrowing from a body that is about to be dropped) would complicate lifetimes.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |
| Mutates | [Config](Config.md) `errors` |

## See Also

| Topic | Link |
|-------|------|
| Collecting struct | [PolicyCommon](PolicyCommon.md) |
| Finalize hysteresis | [PolicyCommon_finish_hyst](PolicyCommon_finish_hyst.md) |
| Shared key parser | [parse_policy_kv](parse_policy_kv.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
