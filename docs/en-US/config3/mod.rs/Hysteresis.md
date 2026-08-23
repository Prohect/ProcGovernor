# Hysteresis struct (config3/mod.rs)

Holds the hysteresis thresholds that decide whether a thread is promoted into (entry), demoted out of (keep), or must remain selected (streak) across consecutive sampling loops of the pool/ideal selectors. One value exists as the global default (`Config::constants`), and each pool or ideal rule may override any subset of the three via its body.

## Syntax

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hysteresis {
    pub entry: f64,
    pub keep: f64,
    pub streak: u8,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `entry` | `f64` | Loading threshold that promotes an unselected thread into a pool/ideal set. Must be finite. |
| `keep` | `f64` | Demotion threshold: a selected thread that falls below this leaves the set. Must be finite. |
| `streak` | `u8` | Number of consecutive loops a thread must satisfy the entry threshold before it is promoted. |

## Remarks

### Why the default pair triggers a warning

`Default` yields `entry: 0.42, keep: 0.69, streak: 2`. This is the exact v2 `ConfigConstants` default pair, kept so shipped v2 configs retain their meaning. But `entry < keep` violates hysteresis semantics: it is easier to stay in than to enter. That contradiction is v2 design bug 3 (the shipped config used `keep: 0.22, entry: 0.30`, the opposite order). Because v3 is strict, `parse` emits a load-time warning whenever `entry < keep`, even when the rule did not set its own hysteresis and the defaults are in force.

### Partial overrides

A pool/ideal rule may set any subset of the three keys. Missing components fall back to the globals at parse time, so `hyst = Some(Hysteresis {...})` means "at least one override was provided", not "all three were". The `PolicyCommon::finish_hyst` helper owns this - see [PolicyCommon_finish_hyst](PolicyCommon_finish_hyst.md).

### Why streak is a blunt, count-based guard

The selector runs every sampling interval, so a thread that flickers across the entry boundary would otherwise be repinned every loop. `streak` requires the thread to be a stable hot thread over several loops before promotion. It is deliberately a simple counter, not a low-pass filter, to keep the hot path allocation-free.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Default from | [`Hysteresis::default`](Hysteresis.md) |
| Used by | [Pool](Pool.md), [IdealRule](IdealRule.md), [Config](Config.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Global defaults on the parsed config | [Config](Config.md) |
| Where overrides are finalized | [PolicyCommon_finish_hyst](PolicyCommon_finish_hyst.md) |
| Pool placement semantics | [Pool](Pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
