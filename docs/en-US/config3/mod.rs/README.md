# config3 module (ProcGovernor)

The `config3` module implements the v3 config DSL (DESIGN_V3.md section 2). It replaces v2's ten positional colon fields and per-field mini-languages with keyed, order-free, optional fields, so adding a new key is never a breaking change. Parsing is strict by construction: an unknown key, unknown alias, unparseable value, or dangling token is a hard error carrying a line number, because silent degradation to a no-op was v2's worst failure mode. The module root re-exports `Builtins` from [cpu_expr](../cpu_expr.rs/Builtins.md) and `migrate` from [migrate](../migrate.rs/migrate.md), so callers only need this module's namespace.

The parsed output is consumed by the v3 engine: [engine3::load](../../engine3/mod.rs/load.md) reads a v3 file, calls [`config3::parse`](parse.md) against live topology, and wraps the resulting `Config` into `Rule3`s via `engine3::translate`. The `-validate` CLI mode is a separate, standalone consumer that parses and prints the report without feeding an engine.

## Structs

| Name | Description |
|------|-------------|
| [Hysteresis](Hysteresis.md) | Global hysteresis defaults and per-pool/ideal overrides (entry, keep, streak). |
| [Pool](Pool.md) | A tier-1 placement pool: module filter, physical cores, ratio, count, span, priority, hysteresis. |
| [IdealRule](IdealRule.md) | One ideal-processor hint rule: cpu set, module filter, hysteresis. |
| [Rule](Rule.md) | A parsed process rule: names, process-level keys, and repeatable pools/ideals. |
| [Config](Config.md) | Aggregate parse result: constants, aliases, rules, warnings, errors, counters. |

## Enums

| Name | Description |
|------|-------------|
| [PrioPolicy](PrioPolicy.md) | Tier-1 priority policy for pool-placed threads. |

## Functions

| Name | Description |
|------|-------------|
| [is_v3_content](is_v3_content.md) | Detects whether a config string is v3 by its first non-comment `@version = 3`. |
| [is_v3_file](is_v3_file.md) | Reads a file and delegates to `is_v3_content`. |
| [validate_file](validate_file.md) | `-validate` entry point: parse a v3 file against live topology and print the report. |
| [parse](parse.md) | Parses v3 config content into a `Config`, collecting errors and warnings. |

## Internal helpers

Private helpers used by the parser. They are documented because they carry the DSL's core control flow.

| Name | Description |
|------|-------------|
| [strip_comment](strip_comment.md) | Removes a `#` comment from one raw line. |
| [logical_lines](logical_lines.md) | Joins `\`-continued and `;`-continued raw lines into logical statements. |
| [brace_depth](brace_depth.md) | Returns the current `{`/`}` nesting depth of a string. |
| [find_top_level](find_top_level.md) | Finds a target char outside any braces/parens. |
| [split_top_level](split_top_level.md) | Splits on a separator outside braces/parens. |
| [parse_directive](parse_directive.md) | Parses `@name = value` directives. |
| [parse_alias](parse_alias.md) | Parses `*name = cpu_expr` alias definitions. |
| [parse_rule](parse_rule.md) | Parses one logical rule line into a `Rule`. |
| [parse_names](parse_names.md) | Parses a rule header into process names (single or group). |
| [parse_field](parse_field.md) | Parses one `key=value` or policy-add field into a `Rule`. |
| [parse_on](parse_on.md) | Parses an `on=` module-prefix list with optional `!prio`. |
| [parse_prio](parse_prio.md) | Strict priority parser that rejects unknown values instead of mapping them to `None`. |
| [parse_policy_kv](parse_policy_kv.md) | Parses a shared key=value inside a `prime+=`/`ideal+=` body. |
| [parse_pool](parse_pool.md) | Parses one `prime+={...}` body into a `Pool`. |
| [parse_ideal](parse_ideal.md) | Parses one `ideal+={...}` body into an `IdealRule`. |

### `PolicyCommon`

| Item | Description |
|------|-------------|
| [PolicyCommon](PolicyCommon.md) | Intermediate collector for pool/ideal key=value fields before they are finalized. |
| [PolicyCommon::new](PolicyCommon_new.md) | Builds an empty collector with all override slots unset. |
| [PolicyCommon::finish_hyst](PolicyCommon_finish_hyst.md) | Merges present overrides with the global hysteresis defaults into `Option<Hysteresis>`. |
| [PolicyCommon::require_cpus](PolicyCommon_require_cpus.md) | Enforces the mandatory `cpus` key and rejects an empty resolved set. |

## Where did the private `Rule`/`Config` impl methods go?

`Rule::new`, `Rule::has_no_settings`, `Config::is_valid`, `Config::print_report`, and `Hysteresis::default` are covered inside their owning type's doc ([Rule](Rule.md), [Config](Config.md), [Hysteresis](Hysteresis.md)), matching the convention of documenting impl methods within the type.

## See Also

| Topic | Link |
|-------|------|
| V3 design spec | [DESIGN_V3.md](../../../../DESIGN_V3.md) |
| cpu expressions | [cpu_expr module](../cpu_expr.rs/README.md) |
| v2 -> v3 migrator | [migrate module](../migrate.rs/README.md) |
| v2 config parser (predecessor) | [config.rs](../../config.rs/README.md) |
| Priority enums | [ProcessPriority](../../priority.rs/ProcessPriority.md), [ThreadPriority](../../priority.rs/ThreadPriority.md), [IOPriority](../../priority.rs/IOPriority.md), [MemoryPriority](../../priority.rs/MemoryPriority.md) |
| Topology detection | [topology.rs](../../topology.rs/README.md) |
| v3 engine | [engine3](../../engine3/mod.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
