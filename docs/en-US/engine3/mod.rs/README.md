# engine3 module (ProcGovernor)

The v3 pool engine is the single placement construct ProcGovernor uses for thread-level optimization. It removes v2's `mode`/`role`/SMT knobs and the positional config: the allocation unit is always the physical core, and a pool's `ratio` alone carries the placement policy (a tier-1 pinned set whose size is `floor(ratio)` per core, plus tier-2 floaters when the ratio has a fraction). The module is split decide/do: `select` decides (pure, handle-free, fully unit-testable), `stats` holds the per-(pid, tid) runtime bookkeeping (handles, cycle counters, hysteresis streaks, current placements), `ledger` records the cross-process phys-core ownership map, `ideal` applies the soft dispatcher-hint layer, and `actuate` executes the decisions against Windows. This module root owns the glue that connects the v3 config to the already-working v2 machinery: translating process-level fields into the legacy `ConfigResult` grade buckets (so v2's `apply_process_level` runs verbatim), building the per-loop core ledger, dispatching per-pid enforcement, and hot-reloading a changed v3 file.

It re-exports the five submodules (`select`, `stats`, `actuate`, `ideal`, `ledger`) and re-exports `stats::Engine` as `Engine`, so call sites do not have to spell the full engine path.

## Structs

| Name | Description |
|------|-------------|
| [Rule3](Rule3.md) | One v3 rule reduced to what the thread-level runtime needs: the name set, `every` cadence, `track` report depth, the ordered pool list, and the ideal rules. Kept in declaration order inside `Runtime3::rules`. |
| [Runtime3](Runtime3.md) | The engine-facing runtime: the ordered rule list, global hysteresis defaults, and the detected topology. Fixed for the process lifetime (cpu hot-add is not targeted). |
| [Loaded3](Loaded3.md) | Output of a successful v3 load: the `Runtime3` plus the translated legacy process-level `ConfigResult` that the existing main loop already drives. |
| [LoadFailed](LoadFailed.md) | Empty marker returned when a v3 config cannot be loaded or parsed; the parse report has already printed the errors. |

## Functions

| Name | Description |
|------|-------------|
| [load](load.md) | Reads and parses a v3 config file, prints the parse report, and on success translates it into a `Loaded3`. |
| [translate](translate.md) | Splits a parsed v3 config into the legacy `ConfigResult` and the engine-side `Rule3` list (module-private). |
| [build_ledger](build_ledger.md) | Builds this loop's global core ledger from the rules and live pids, claiming each pool's tier-1 placement footprint in declaration order then pid order. |
| [apply_rule](apply_rule.md) | Per-pid v3 enforcement entry used by `main.rs`: prefetch, select, place, actuate, ideal, and demote for one process for one loop. |
| [hotreload](hotreload.md) | v3 counterpart of the v2 config hot-reload; on a changed file it resets the whole engine state and reports changed vs unchanged. |

## Methods

| Name | Description |
|------|-------------|
| [Runtime3::rule_for](Runtime3_rule_for.md) | Finds the single `Rule3` that owns a process name (duplicate names resolve last-wins, so at most one rule contains a given name). |

## See Also

| Topic | Link |
|-------|------|
| Design spec | [DESIGN_V3.md](../../../../DESIGN_V3.md) |
| select module (pure decision core) | [select.rs](../select.rs/README.md) |
| stats module (stateful runtime edge) | [stats.rs](../stats.rs/README.md) |
| ledger module (core ownership) | [ledger.rs](../ledger.rs/README.md) |
| actuate module (Windows execution) | [actuate.rs](../actuate.rs/README.md) |
| ideal module (soft dispatcher hints) | [ideal.rs](../ideal.rs/README.md) |
| main loop integration | [apply_config](../../main.rs/apply_config.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
