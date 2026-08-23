# translate_cpu_spec function (migrate.rs)

Converts a v2 cpu spec string into v3 cpu-spec syntax. v2 uses `;` as the list separator; v3 uses `,`.

## Syntax

```rust
fn translate_cpu_spec(spec: &str) -> String
```

## Parameters

`spec: &str`

A v2 cpu spec, e.g. `0-7;11;16-19`, `*ecore`, or `0xFF`.

## Return value

`String` - the v3 text.

## Remarks

### The transformation

The spec is trimmed. If it already starts with `*` (alias reference) or `0x`/`0X` (hex mask), it is returned unchanged - those forms are identical in v2 and v3. Otherwise it is split on `;`, each part trimmed and emptied dropped, then joined with `, `.

### Why parentheses are NOT added

DESIGN_V3.md 6 says lists inside algebra get parentheses, but the v3 parens rule only bites under `+`/`-` algebra, which v2's cpu specs cannot express at all (v2 `;` is a plain list separator, not an operator). So a plain comma list like `0-7, 11, 16-19` stays legal and is emitted without parens. Only `translate_prime`/`translate_ideal` emit `+`/`-` shapes (via `*a*b` chaining), and those go through `segment_cpus` and the pool wrapper rather than this function.

### Empty/unparseable handling

If the spec trims to empty, the join of zero parts is an empty string. Whether that is acceptable is decided by the caller: `checked_cpu_spec` and `segment_cpus` guard their inputs, so an invalid spec never silently becomes an empty v3 value here.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [checked_cpu_spec](checked_cpu_spec.md), [segment_cpus](segment_cpus.md), [translate_fields](translate_fields.md), [migrate_content](migrate_content.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Guarded wrapper | [checked_cpu_spec](checked_cpu_spec.md) |
| Chained-segment resolver | [segment_cpus](segment_cpus.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
