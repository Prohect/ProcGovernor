# parse_policy_kv function (config3/mod.rs)

Parses one key=value inside a `prime+={ ... }` or `ideal+={ ... }` body, for the keys shared by both policy kinds. It returns `false` for a key it does not recognize so the caller can apply its own key handling.

## Syntax

```rust
fn parse_policy_kv(
    key: &str,
    value: &str,
    line_no: usize,
    common: &mut PolicyCommon,
    seen: &mut HashSet<String>,
    cfg: &mut Config,
    builtins: &Builtins,
) -> bool
```

## Parameters

`key: &str`

The lowercased key, e.g. `cpus`, `on`, `entry`, `keep`, `streak`.

`value: &str`

The trimmed value.

`line_no: usize`

Used in diagnostics.

`common: &mut PolicyCommon`

The collector to write into.

`seen: &mut HashSet<String>`

Tracks which recognized keys were already used, for duplicate-key detection.

`cfg: &mut Config`

Diagnostic buffer and `aliases` map.

`builtins: &Builtins`

Passed through to cpu expression evaluation.

## Return value

`bool` - `true` if the key was recognized and handled (including when a duplicate was rejected); `false` if the key is not in the shared set, leaving `seen` untouched so the caller can report the unknown key in its own vocabulary.

## Remarks

### The shared key set

Both pools and ideals accept `cpus`, `on`, `entry`, `keep`, `streak`; this function is the single place they are decoded. Pool-only keys (`ratio`, `n`, `span`, `prio`) are intentionally NOT handled here; `parse_pool` handles those after this returns `false`.

### Why `seen` is not touched on an unrecognized key

The caller's key sets differ between pools and ideals, and only recognized keys get duplicate tracking. If this function inserted an unknown key into `seen`, a later duplicate of that unknown key would be reported as a duplicate rather than as an unknown key - confusing and less precise. By leaving `seen` alone on `false`, the caller owns both the unknown-key error and its dedup.

### Duplicate keys are reported here

A recognized key repeated in the same body is a hard error (`duplicate key '<key>' in policy body`). This is the strict-parse rule applied inside a body, not just at the rule level.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |
| Uses | [cpu_expr::eval](../cpu_expr.rs/eval.md), [parse_on](parse_on.md) |
| Mutates | [PolicyCommon](PolicyCommon.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Collecting struct | [PolicyCommon](PolicyCommon.md) |
| Pool builder | [parse_pool](parse_pool.md) |
| Ideal-rule builder | [parse_ideal](parse_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
