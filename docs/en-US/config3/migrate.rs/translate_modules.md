# translate_modules function (migrate.rs)

Converts a v2 module list into a v3 `on=` list. v2 separates modules with `;` and keeps their `!prio` suffixes; v3 uses `,`.

## Syntax

```rust
fn translate_modules(mods: &str) -> String
```

## Parameters

`mods: &str`

A v2 module list, e.g. `a.exe!normal;b.dll`.

## Return value

`String` - the v3 comma-joined list, e.g. `a.exe!normal, b.dll`.

## Remarks

### The mapping is 1:1

Each `;`-separated module maps directly onto one v3 `on=` item, retaining any `!prio` suffix unchanged. The `!prio` per-module priority syntax is identical in both versions, so no rewriting is needed here.

### Empty modules are dropped

Empty parts (from a trailing `;` or double `;`) are filtered out. This keeps an `on=` list from containing empty items, which v3's `parse_on` rejects as a hard error.

### Why no note about parens

Like `translate_cpu_spec`, there is no algebra here: `on=` is a plain comma list in v3, so no parentheses are needed. Only `+`/`-` in a cpu expression forces parens, and module lists never contain operators.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_prime](translate_prime.md), [translate_ideal](translate_ideal.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Prime translator | [translate_prime](translate_prime.md) |
| Ideal translator | [translate_ideal](translate_ideal.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
