# PolicyCommon::new method (config3/mod.rs)

Builds an empty `PolicyCommon` collector, with every override slot unset. It is the factory used by `parse_pool` and `parse_ideal` at the start of each policy body.

## Syntax

```rust
fn new() -> Self
```

## Parameters

None.

## Return value

`Self` - a `PolicyCommon` where `cpus`, `entry`, `keep`, `streak` are `None` and `on` is empty. The `None` slots are what mark "this override was not seen in the body", so later `finish_hyst` can distinguish inherit-from-global from an explicit value.

## Remarks

This is a plain `Default`-style constructor, but it is written as an explicit `new` rather than `#[derive(Default)]` purely for readability at the two call sites - a body always starts from a known-empty state. The empty `Vec` for `on` is the "any thread" filter.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |

## See Also

| Topic | Link |
|-------|------|
| Collecting struct | [PolicyCommon](PolicyCommon.md) |
| Finalize hysteresis | [PolicyCommon_finish_hyst](PolicyCommon_finish_hyst.md) |
| Require cpus | [PolicyCommon_require_cpus](PolicyCommon_require_cpus.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
