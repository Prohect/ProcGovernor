# get_config_help_lines function (cli.rs)

Returns a vector of static string slices containing the **v3** configuration file format documentation template. This template is printed by `-helpall` and mirrors the header block of the shipped `config/config.ini` so the binary and the shipped config never document two different formats.

## Syntax

```rust
pub fn get_config_help_lines() -> Vec<&'static str>
```

## Parameters

This function takes no parameters.

## Return value

`Vec<&'static str>` - A vector containing one or more static string slices, each holding a multi-line comment block that documents the v3 configuration file format. The strings use `##` comment prefixes so they can be written directly into `.ini` configuration files.

## Remarks

The returned template covers the following sections:

| Section | Description |
|---------|-------------|
| **v3 marker** | The first non-comment line MUST be `@version = 3`; it selects the v3 parser. Points to `-validate`, `-topology`, and `-migrate` as the companion tools. |
| **Statements** | One-per-line grammar: `@name = value` directives (hysteresis defaults `@entry`/`@keep`/`@streak`), `*name = cpu_expr` alias definitions, `name: k=v; ...` rules, `label { ... }: k=v; ...` groups, and line-wrapping via a leading `;` or trailing `\`. |
| **CPU expressions** | `all` / `pcores` / `ecores` built-ins derived from the detected topology (hyper-thread proof), `0-7` ranges, `5` single index (NOT a bitmask), `(0,1,4-6)` lists, `0xFF` legacy hex masks, and `+` / `-` union/subtract operators. |
| **Rule keys** | `prio`, `job` (kernel-enforced, child-proof), `aff`, `set`, `reset_ideal`, `io`, `mem`, `every`, `track`, and the repeatable thread-pool blocks: `prime+={ cpus=...; n=...; ratio=...; span=...; on=...; prio=...; entry/keep/streak=... }` and `ideal+={ cpus=...; on=... }`. |
| **Notes** | Pool overlap is intentional and resolved by declaration order via the global ledger; v2's "float all prime threads" has no exact v3 form; no HT on/off alias blocks; legacy v2 positional configs still parse but should be migrated. |

### Usage contexts

- **[print_config_help](print_config_help.md)** iterates over the returned vector and logs each element to the console.
- **[print_help_all](print_help_all.md)** calls `print_config_help` as the second half of the full help output.
- Unlike the v2-era version, this template is **not** embedded by `-convert`. The Process Lasso converter still emits v2 positional rules, so `config::convert` embeds [get_v2_config_help_lines](get_v2_config_help_lines.md) instead to keep the output file's header in sync with the rules it writes.

### v2 vs v3 split

The config help was split into two functions once the v3 format replaced the v2 positional format as the primary format. `get_config_help_lines` documents the current v3 format (the one users see in `-helpall`), while `get_v2_config_help_lines` preserves the legacy format solely as an embedded header for the converter output. This documents why the two formats coexist: the runtime ships v3, but the converter's output must still be valid v2 syntax.

### Design note

The function returns `Vec<&'static str>` rather than a single `&'static str` to allow callers to iterate and process individual blocks independently. Currently, the vector contains a single element, but the signature supports future expansion into multiple logical sections.

## Requirements

| | |
|---|---|
| **Module** | `src/cli.rs` |
| **Callers** | [print_config_help](print_config_help.md), [print_help_all](print_help_all.md) |
| **Callees** | None |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [cli.rs](README.md) |
| Prints the config help to console | [print_config_help](print_config_help.md) |
| Full help printer | [print_help_all](print_help_all.md) |
| Legacy v2 config help | [get_v2_config_help_lines](get_v2_config_help_lines.md) |
| CLI argument parser | [parse_args](parse_args.md) |
| v3 config parser | [config3](../config3/mod.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
