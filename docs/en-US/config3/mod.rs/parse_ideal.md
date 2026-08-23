# parse_ideal function (config3/mod.rs)

Parses one `ideal+={ ... }` policy body into an `IdealRule` and appends it to the owning rule. It accepts only the shared policy keys and rejects pool-only keys.

## Syntax

```rust
fn parse_ideal(body: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins)
```

## Parameters

`body: &str`

The trimmed text inside the braces, e.g. `cpus=*pN56; on=audio.dll`.

`line_no: usize`

Used in diagnostics.

`rule: &mut Rule`

The rule receiving the new ideal rule.

`cfg: &mut Config`

Shared diagnostics and `aliases`.

`builtins: &Builtins`

Passed through to cpu expression evaluation.

## Return value

None. An `IdealRule` is pushed to `rule.ideals` (or diagnostics are added).

## Remarks

### Only shared keys are allowed

An ideal rule has no placement footprint to size, so `ratio`, `n`, `span`, and `prio` are not meaningful. The body delegates each key to `parse_policy_kv`; any key that returns `false` is an `unknown ideal key '<key>'` hard error. This is stricter than pools, where unknown-but-pool keys are handled locally: an ideal body with a ratio is simply rejecting an unsupported option.

### Shared keys and hysteresis

The shared keys `cpus` (required), `on`, `entry`, `keep`, `streak` are decoded identically to pools. After the body is parsed, `require_cpus` enforces a non-empty cpu set, and `finish_hyst` merges any overrides with the global defaults. No `span` clamping applies because an ideal is a hint, not a pin: it does not deal slots and has no logical-per-thread count.

### Why separate from parse_pool

Ideals differ from pools in enforcement (hint vs pin), in keys (no sizing), and in lifecycle (restore-previous-ideal on demotion). Keeping `parse_ideal` separate means a body's key vocabulary is validated per-type without an extra `kind` flag threading through the pool code.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_field](parse_field.md) |
| Uses | [parse_policy_kv](parse_policy_kv.md), [PolicyCommon](PolicyCommon.md) |
| Mutates | [Rule](Rule.md).`ideals` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Ideal-rule type | [IdealRule](IdealRule.md) |
| Shared key parser | [parse_policy_kv](parse_policy_kv.md) |
| Owning rule | [Rule](Rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
