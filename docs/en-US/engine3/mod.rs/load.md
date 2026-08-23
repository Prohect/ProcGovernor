# load function (engine3/mod.rs)

Loads and parses a v3 config file, prints the parse report, and on success translates it into a `Loaded3`. It is the v3 analogue of the v2 `read_config`, and the two are chosen apart by `config3::is_v3_file` in `main.rs` so the v2 parser never sees a v3 file and vice versa.

## Syntax

```rust
pub fn load(path: &str) -> Result<Loaded3, LoadFailed>
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `path` | `&str` | Path to the v3 config file. |

## Return value

`Result<Loaded3, LoadFailed>` -- `Ok(Loaded3)` with the translated runtime plus legacy config, or `Err(LoadFailed)` when the file is unreadable or the config fails parse/validation.

## Remarks

The function does four things in order:

1. Reads the file with `std::fs::read_to_string`. On error it logs `Cannot open config file` and returns `Err(LoadFailed)`.
2. Detects the topology (`Topology::detect`) and builds the `Builtins` alias set from it (`Builtins::from_topology`), because the parser resolves `pcores`/`ecores`/`all` aliases against the actual hardware.
3. Parses the content via `config3::parse`, which prints the report and records errors in the config.
4. If the config is not valid, returns `Err(LoadFailed)`; the report already printed the errors, so the caller just bails. Otherwise calls `translate` to split the parsed config into `Loaded3`.

The error path is intentionally silent beyond the report. The marker `LoadFailed` has no fields because there is nothing more to say that the report did not already say; the caller only needs to know "don't proceed".

For the hot-reload case this asymmetry matters: `load` failing is not fatal, it just means keep the previous configuration.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `main.rs` (initial load), `hotreload` (reload of a changed file) |
| **Callees** | `Topology::detect`, `Builtins::from_topology`, `config3::parse`, `translate` |
| **Dependencies** | [Runtime3](Runtime3.md), [Loaded3](Loaded3.md), [LoadFailed](LoadFailed.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Parse and topo setup | [config3::parse](../../config3/mod.rs/parse.md) |
| Split into runtime + config | [translate](translate.md) |
| Failure marker | [LoadFailed](LoadFailed.md) |
| Reload path | [hotreload](hotreload.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
