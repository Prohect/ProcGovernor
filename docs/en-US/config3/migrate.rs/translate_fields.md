# translate_fields function (migrate.rs)

Maps the v2 positional fields (DESIGN_V3.md 2.4) onto v3 key=value fields. It is the per-rule heart of the migration.

## Syntax

```rust
fn translate_fields(fields: &[&str], known_aliases: &HashSet<String>, line_no: usize, warnings: &mut Vec<String>) -> TranslatedRule
```

## Parameters

`fields: &[&str]`

The positional fields after the process name, in v2 order: priority, job_affinity, affinity, cpuset, prime, io_priority, memory_priority, ideal, grade. `field(idx)` returns the trimmed `idx`-th field or `""` when out of bounds.

`known_aliases: &HashSet<String>`

Lowercased alias names defined so far.

`line_no: usize`

Used in warnings.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`TranslatedRule` - the base fields and the policy lines.

## Remarks

### Positional mapping (design 2.4)

| v2 field (index) | v3 key | Notes |
|------------------|--------|-------|
| 0 priority | `prio` | via `prio_field`. |
| 1 job_affinity | `job` | via `checked_cpu_spec`. |
| 2 affinity | `aff` | via `checked_cpu_spec`. |
| 3 cpuset | `set` (leading `@` -> `reset_ideal=true`). |
| 4 prime | `prime+=...` (and `track=N` from a `?` prefix) via `translate_prime`. |
| 5 io_priority | `io` | via `prio_field`. |
| 6 memory_priority | `mem` | via `prio_field`. |
| 7 ideal OR grade | `ideal+=...` / `every` field 8 grade | see below. |

The `reset_ideal` flag is emitted only when the cpuset had a leading `@` AND the cpuset spec is non-empty/non-zero - `@0` does not reset anything, so it is dropped.

### The ideal/grade dual field

v2 field 7 is either an ideal spec or a grade. The translator mirrors v2's dispatcher exactly: a field 7 that starts with `*` or equals `0` is treated as an ideal spec (and then field 8, if present, is the grade); otherwise, if field 7 parses as an integer it is the grade; otherwise it is treated as an ideal spec. `grade = 1` is default; a non-1 grade is emitted as `every=<grade>`, and an unparseable grade is dropped with a warning (v2 used 1).

### Track is emitted after grade

A `track=N` from the prime field is emitted as a base field (`track=N`) only when the prime prefix was present. This is the v2 `?N`/`??N` exit-report top-N.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [migrate_content](migrate_content.md) |
| Uses | [prio_field](prio_field.md), [checked_cpu_spec](checked_cpu_spec.md), [translate_prime](translate_prime.md), [translate_ideal](translate_ideal.md) |
| Produces | [TranslatedRule](TranslatedRule.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Prime translation | [translate_prime](translate_prime.md) |
| Ideal translation | [translate_ideal](translate_ideal.md) |
| Priority translation | [prio_field](prio_field.md) |
| Intermediate result | [TranslatedRule](TranslatedRule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
