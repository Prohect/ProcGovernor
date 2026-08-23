# validate_file function (config3/mod.rs)

The `-validate` entry point for v3 files. It reads a config file, parses it against the live machine topology, and prints the report. As a standalone tools consumer it prints and discards the parsed `Config`; the engine path ([engine3::load](../../engine3/mod.rs/load.md)) instead passes that `Config` through `engine3::translate` to build the loaded `Rule3` set.

## Syntax

```rust
pub fn validate_file(path: &str)
```

## Parameters

`path: &str`

The filesystem path to the v3 config file.

## Return value

None. The result is written to the log output.

## Remarks

### Why validate against live topology

The v3 parser evaluates cpu expressions (including the `pcores`/`ecores`/`all` built-ins and the final out-of-range check) against a `Builtins` snapshot derived from `Topology::detect()`. Validating against the real machine makes a config that is syntactically fine but references nonexistent cpus fail loudly here, rather than at next service start.

### The function is read-only for the file

It reads the file, detects topology, parses, and prints. It does not write anything back, so `validate` is a safe pre-flight check that can be run at any time.

### Error paths

If the file cannot be read, it logs `Cannot open config file` and returns. It does not fall through to detection because the parse needs content; the read failure is the whole story.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Depends on | [parse](parse.md), [Builtins::from_topology](../cpu_expr.rs/Builtins_from_topology.md), [Topology](../../topology.rs/README.md) |
| Consumes | `-validate` CLI mode |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Parser entry point | [parse](parse.md) |
| Builtins source | [Builtins_from_topology](../cpu_expr.rs/Builtins_from_topology.md) |
| Report printing | [Config](Config.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
