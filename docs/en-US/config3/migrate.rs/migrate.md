# migrate function (migrate.rs)

The `-migrate` CLI entry point. It requires both `-in` and `-out`, translates the input file, writes the v3 output, then re-parses the result with the real v3 parser so a bad migration is loud now rather than at next service start.

## Syntax

```rust
pub fn migrate(in_file: Option<String>, out_file: Option<String>)
```

## Parameters

`in_file: Option<String>`

The `-in` path, required. If `None`, an error is logged and the function returns.

`out_file: Option<String>`

The `-out` path, required. If `None`, an error is logged and the function returns.

## Return value

None. Results are written to the log output (`log!`).

## Remarks

### Enforced asymmetry with convert

`migrate` mirrors the `-migrate` mode specified in DESIGN_V3.md section 6 and the convert-style CLI contract in [config.rs convert](../../config.rs/convert.md): both `-in` and `-out` are mandatory. Migrating is not a dry-run option; it produces a real file, so dropping either side is a usage error.

### Why re-parse after writing

The translation is structural, and v2's permissiveness means some constructs (unparseable cpu specs, unknown priorities, aliases that were never validated) may not survive v3 strictness. Rather than trust `migrate_content`, `migrate` writes the output and then runs `parse` on it against live topology. Errors and warnings from that re-parse are reported so the user sees exactly what needs manual attention - a bad migration should fail at migration time, not silently at the next service start.

### Dry-run is not supported here

`migrate` writes `output` to `out_path` unconditionally once `migrate_content` succeeds. If either read or write fails, an error is logged and the function returns without attempting the re-parse. The re-parse is only meaningful after a successful write.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Uses | [migrate_content](migrate_content.md), [parse](../mod.rs/parse.md), [Builtins::from_topology](../cpu_expr.rs/Builtins_from_topology.md) |
| Consumes | `-migrate` CLI mode |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Translator | [migrate_content](migrate_content.md) |
| v3 parser | [../mod.rs/parse](../mod.rs/parse.md) |
| Result type | [Migration](Migration.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
