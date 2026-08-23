# parse_pool function (config3/mod.rs)

Parses one `prime+={ ... }` policy body into a `Pool` and appends it to the owning rule. It handles both the shared policy keys and the pool-only keys (`ratio`, `n`, `span`, `prio`).

## Syntax

```rust
fn parse_pool(body: &str, line_no: usize, rule: &mut Rule, cfg: &mut Config, builtins: &Builtins)
```

## Parameters

`body: &str`

The trimmed text inside the braces, e.g. `n=1; cpus=pcores; on=engine.dll`.

`line_no: usize`

Used in diagnostics.

`rule: &mut Rule`

The rule receiving the new pool.

`cfg: &mut Config`

Shared diagnostics and `aliases`.

`builtins: &Builtins`

Passed through to cpu expression evaluation.

## Return value

None. A `Pool` is pushed to `rule.pools` (or diagnostics are added).

## Remarks

### Field splitting and key dispatch

The body is split on top-level `;`. Each part is split on `=`; a part with no `=` is a `dangling token` error. Recognized shared keys go through `parse_policy_kv`; pool-only keys are handled here, and any other key is an `unknown pool key` error. Duplicate keys (shared or pool-only) are hard errors via the shared `seen` set.

### Pool-only keys

| Key | Default | Validation |
|-----|---------|------------|
| `ratio` | `1.0` | must parse as `f64` and be `>= 1.0`. |
| `n` | `None` (meaning `floor(C * ratio)`) | must be `>= 1`. |
| `span` | `1` | must be `>= 1`; clamped to the pool's logical cpu count with a warning when larger. |
| `prio` | `Boost1` | `boost1`/`none` keywords, else a thread priority via `parse_prio`. |

The `ratio >= 1.0` check also rejects `NaN`, because `parse::<f64>` accepts `NaN` and `NaN >= 1.0` is `false`. An integer `ratio` round-robins exactly `ratio` threads per core; a fractional `ratio` produces a hard tier plus floaters.

### Why `span` warns-and-clamps instead of erroring

A span wider than the pool's physical core count can never be fully dealt, but the config is still meaningful - it just pins each thread to fewer logical cpus than asked. Erroring would reject a config that is only narrowly over-specified, so the parser clamps and warns (design 3).

### Finalize and push

After the keys are parsed, `require_cpus` enforces that a non-empty `cpus` was given (a hard error otherwise). `finish_hyst` merges any hysteresis overrides with the globals. The resulting `Pool` is pushed with defaults filled in (`ratio=1.0`, `span=clamped`, `prio=Boost1`).

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_field](parse_field.md) |
| Uses | [parse_policy_kv](parse_policy_kv.md), [PolicyCommon](PolicyCommon.md), [parse_prio](parse_prio.md) |
| Mutates | [Rule](Rule.md).`pools` |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Pool type | [Pool](Pool.md) |
| Shared key parser | [parse_policy_kv](parse_policy_kv.md) |
| Owning rule | [Rule](Rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
