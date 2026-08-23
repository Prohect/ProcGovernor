# get_v2_config_help_lines function (cli.rs)

Returns a vector of static string slices containing the legacy **v2** configuration file format documentation template. It is kept solely for the Process Lasso converter: `config::convert` embeds these lines as a header comment in the output file so that file's header documents the same v2 positional rules it writes.

## Syntax

```rust
pub fn get_v2_config_help_lines() -> Vec<&'static str>
```

## Parameters

This function takes no parameters.

## Return value

`Vec<&'static str>` - A vector containing one or more static string slices, each holding a multi-line comment block that documents the legacy v2 configuration file format. The strings use `##` comment prefixes so they can be written directly into `.ini` configuration files.

## Remarks

The returned template covers the following sections:

| Section | Description |
|---------|-------------|
| **Config format** | The colon-delimited rule syntax: `process_name:priority:job_affinity:affinity:cpuset:prime_cpus[@prefixes]:io_priority:memory_priority:ideal_processor:grade`. Documents each field, including the kernel-enforced `job_affinity`, the per-process `affinity`, the soft `cpuset`, and the prime-thread `prime_cpus`. |
| **CPU specification formats** | `0` (don't modify), `0-7` ranges, `0;4;8` individual CPUs, `0-7;64-71` multi-range for >64-core systems, `7` single CPU (NOT a bitmask), `0xFF` hex bitmask, and `*alias` references. |
| **Priority levels** | Valid values for `priority`, `io_priority`, and `memory_priority`, plus the `none` escape to keep a Windows default. |
| **Ideal processor syntax** | The `*alias[@prefix1;prefix2;...]` format and the multi-segment form `*p@engine.dll*e@helper.dll` for different CPUs per module. |
| **Process groups** | The `{ }` grouping form for multiple processes under one rule, with named and anonymous variants and single-line / multi-line syntax. |

### Why this exists alongside the v3 template

The config grammar moved to the v3 statement format (`@version = 3`, `name: k=v`, `prime+={ ... }` pools), which [get_config_help_lines](get_config_help_lines.md) documents and which `-helpall` prints. However, the Process Lasso converter still emits v2 positional rules, so its generated file must carry a v2 header that matches those rules. This function is that v2 header; it is deliberately never printed by any help mode.

### Output mechanism

The vector is consumed by `config::convert` (in `config.rs`), which iterates the lines and writes them as leading comment text before the converted rules. [print_config_help](print_config_help.md) and [print_help_all](print_help_all.md) iterate [get_config_help_lines](get_config_help_lines.md) instead and never touch this v2 template.

## Requirements

| | |
|---|---|
| **Module** | `src/cli.rs` |
| **Callers** | `config::convert` |
| **Callees** | None |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [cli.rs](README.md) |
| Current v3 config help | [get_config_help_lines](get_config_help_lines.md) |
| Prints the v3 config help to console | [print_config_help](print_config_help.md) |
| Full help printer | [print_help_all](print_help_all.md) |
| CLI argument parser | [parse_args](parse_args.md) |
| Configuration parser (v2) | [ConfigResult](../config.rs/ConfigResult.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
