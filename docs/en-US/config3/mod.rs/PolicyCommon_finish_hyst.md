# PolicyCommon::finish_hyst method (config3/mod.rs)

Finalizes a `PolicyCommon`'s optional hysteresis overrides into a single `Option<Hysteresis>`, filling any missing component from the parsed config's global defaults.

## Syntax

```rust
fn finish_hyst(&self, cfg: &Config) -> Option<Hysteresis>
```

## Parameters

`cfg: &Config`

The parsed config whose `constants` hold the global `@entry`/`@keep`/`@streak` defaults.

## Return value

`Option<Hysteresis>`:

- `None` if all three override slots were unset (no override was provided at all).
- `Some(Hysteresis { ... })` if at least one slot was set, where each unset component is taken from `cfg.constants`.

## Remarks

### The subtle meaning of `Some` versus `None`

`Some` means "at least one component was overridden", not "all three were". This matters because the engine must be able to tell "use the globals for everything" (`None`) from "use these globals except override `entry`" (`Some` with the inherited `keep`/`streak`). A pool that sets only `entry` still records the inherited `keep` and `streak` at parse time, so later consumer code does not need to re-read the globals.

### Why not store an override struct of Options

The `Pool`/`IdealRule` `hyst` field is a concrete `Option<Hysteresis>`; keeping partially-specified overrides as a parallel struct would leak the three-way `None` bookkeeping into every consumer. Flattening here means the consumer simply unwraps or uses `None`.

### Interaction with the entry<keep warning

When a body overrides only `entry`, and the inherited `keep` is larger, the result may violate `entry >= keep`. The parser does not re-check per-pool hysteresis here; the global warning in `parse` is the load-time guard, and the engine is expected to clamp or honor the values as given.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |
| Reads | [Config](Config.md) `constants` |

## See Also

| Topic | Link |
|-------|------|
| Collecting struct | [PolicyCommon](PolicyCommon.md) |
| Hysteresis type | [Hysteresis](Hysteresis.md) |
| Require cpus | [PolicyCommon_require_cpus](PolicyCommon_require_cpus.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
