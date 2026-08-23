# LoadFailed struct (engine3/mod.rs)

A zero-field marker type returned as the `Err` arm of `load` when a v3 config cannot be read, parsed, or validated. It carries no data by design: the parse report has already printed every error to the log by the time `load` returns `Err(LoadFailed)`, so the caller's only job is to decide whether to bail (initial load) or keep the previous configuration (hot reload).

## Syntax

```rust
#[derive(Debug)]
pub struct LoadFailed;
```

## Members

This struct has no members. It is a unit struct used only to make the `Result<Loaded3, LoadFailed>` error type meaningful.

## Remarks

The marker exists for two reasons (recorded in the source comment): it keeps the load result's error typed instead of a bare `()`, and it keeps `clippy::result_unit_err` from firing. The value never needs to be read because the failure was already described by `log!` inside `load` (unreadable file) or by `cfg.print_report()` (parse errors).

`main.rs` behavior depends on which load it is:

- **Initial load** (`main`): `Err(_) => return Ok(())` -- the config is unusable, so the service exits without starting the loop.
- **Hot reload** (`hotreload`): `Err(_) => log and keep the previous configuration` -- a transient bad edit should not kill a running governor.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/mod.rs` |
| **Callers** | `load`'s `Err` arm, `main.rs`, `hotreload` |
| **Produced on** | File read failure, parse error, or failed `is_valid()` validation |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [engine3](README.md) |
| Success counterpart | [Loaded3](Loaded3.md) |
| Producer | [load](load.md) |
| Reload handling | [hotreload](hotreload.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
