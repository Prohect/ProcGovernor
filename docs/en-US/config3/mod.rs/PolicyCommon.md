# PolicyCommon struct (config3/mod.rs)

A private intermediate collector for the key=value fields that pools and ideal rules share. It accumulates `cpus`, `on`, `entry`, `keep`, and `streak` while a `prime+={ ... }` or `ideal+={ ... }` body is being parsed, then finalizes them into a `Pool` or `IdealRule`.

## Syntax

```rust
struct PolicyCommon {
    cpus: Option<Vec<u32>>,
    on: Vec<(String, Option<ThreadPriority>)>,
    entry: Option<f64>,
    keep: Option<f64>,
    streak: Option<u8>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `cpus` | `Option<Vec<u32>>` | Resolved cpu set; required at finalize time. |
| `on` | `Vec<(String, Option<ThreadPriority>)>` | Module-prefix filters (empty = any thread). |
| `entry` | `Option<f64>` | Per-pool/ideal entry threshold override. |
| `keep` | `Option<f64>` | Per-pool/ideal keep threshold override. |
| `streak` | `Option<u8>` | Per-pool/ideal streak override. |

## Remarks

### Why a shared collector exists

`parse_pool` and `parse_ideal` accept the same five keys (`cpus`, `on`, `entry`, `keep`, `streak`). Rather than duplicate that parsing and duplicate-key bookkeeping, both delegate the shared keys to `parse_policy_kv`, which fills a `PolicyCommon`. The pool-only keys (`ratio`, `n`, `span`, `prio`) and the ideal-only absence thereof stay in their respective callers, so the key sets remain per-type while the shared subset is written once.

### The `Option` on each field means "not seen"

A missing override component (e.g. a pool that sets `entry` but not `keep`) must fall back to the globals. `finish_hyst` treats a field being `None` as "inherit the global", and returns `Some(Hysteresis ...)` whenever at least one field was present. So `hyst = Some` means "an override was given", never "all three were".

### This is deliberately not pub

`PolicyCommon` is an internal scratch type. It is never exposed in the parsed `Config`; only the finalized `Pool`/`IdealRule` (with a complete or inherited `Hysteresis`) escapes the parser.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md), [parse_policy_kv](parse_policy_kv.md) |
| Duration | Per policy body; dropped after finalize |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Factory | [PolicyCommon_new](PolicyCommon_new.md) |
| Finalize hysteresis | [PolicyCommon_finish_hyst](PolicyCommon_finish_hyst.md) |
| Require cpus | [PolicyCommon_require_cpus](PolicyCommon_require_cpus.md) |
| Shared key parser | [parse_policy_kv](parse_policy_kv.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
