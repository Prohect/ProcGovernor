# print_config_help function (cli.rs)

Prints the v3 configuration file format documentation to the active output (console or log file). This function iterates over the lines returned by [get_config_help_lines](get_config_help_lines.md) and writes each one using the project's `log!` macro.

## Syntax

```rust
pub fn print_config_help()
```

## Parameters

This function takes no parameters.

## Return value

This function does not return a value.

## Remarks

`print_config_help` is a thin wrapper around [get_config_help_lines](get_config_help_lines.md). It exists as a separate function so that the help text can be printed independently (e.g., from a future `--help-config` flag) or composed with other help sections as [print_help_all](print_help_all.md) does.

Unlike [print_help](print_help.md) and [print_help_all](print_help_all.md), this function does **not** set the console output flag (`get_use_console!()`) itself. When called as part of `print_help_all`, the flag is already set by the caller; when called standalone, the caller is responsible for ensuring the output destination is configured.

The configuration help text covers the **v3** format:

- **v3 marker** - The required `@version = 3` first line.
- **Statements** - Directives, alias definitions, rules, groups, and line-wrapping syntax.
- **CPU expressions** - `all` / `pcores` / `ecores` built-ins, ranges, indices, lists, hex masks, and `+` / `-` operators.
- **Rule keys** - Process-level keys (`prio`, `job`, `aff`, `set`, `io`, `mem`, `every`, `track`) and the repeatable pool / ideal blocks.
- **Notes** - Pool overlap and declaration-order claiming, HT behavior, and legacy v2 migration.

### v2 vs v3 split

This function always prints the **current v3** format via [get_config_help_lines](get_config_help_lines.md). The legacy v2 template is kept in [get_v2_config_help_lines](get_v2_config_help_lines.md) and is embedded only by `config::convert` - it is never printed through this function, so the `-helpall` output never documents a format the runtime no longer uses as its primary.

## Requirements

| | |
|---|---|
| **Module** | `src/cli.rs` |
| **Callers** | [print_help_all](print_help_all.md) |
| **Callees** | [get_config_help_lines](get_config_help_lines.md), `log!` macro |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [cli.rs](README.md) |
| Help text source | [get_config_help_lines](get_config_help_lines.md) |
| Legacy v2 help text | [get_v2_config_help_lines](get_v2_config_help_lines.md) |
| Full help printer | [print_help_all](print_help_all.md) |
| CLI help printer | [print_cli_help](print_cli_help.md) |
| v3 config parser | [config3](../config3/mod.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
