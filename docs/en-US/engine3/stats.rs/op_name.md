# op_name function (engine3/stats.rs)

Maps an `Operation` enum variant to the short string used in error log lines. It is the renderer behind `log_win_error`, and it exists because `Operation` is not `Copy` (and cannot be printed directly as a clean log tag).

## Syntax

```rust
fn op_name(op: &Operation) -> &'static str
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `op` | `&Operation` | The operation to render. |

## Return value

`&'static str` -- the operation's log tag: `SET_THREAD_SELECTED_CPU_SETS`, `SET_THREAD_PRIORITY`, `QUERY_THREAD_CYCLE_TIME`, or `OP` for any other variant.

## Remarks

`op_name` is called on a `&Operation` (by reference) precisely so it can run before `log_win_error` consumes the `Operation` by value in `is_new_error`. The function only needs to read the variant, so a reference is enough and avoids a copy.

The default arm `OP` covers operation variants the engine does not expect on this path (the engine only ever logs these three). Keeping the default rather than panicking makes the logging robust to future `Operation` variants being added without a matching arm.

It is module-private (no `pub`): it is a pure helper for `log_win_error`, and no external module needs the raw tag.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `log_win_error` |
| **Callees** | None |
| **Dependencies** | [Operation](../../logging.rs/Operation.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Calls it | [log_win_error](log_win_error.md) |
| Operation enum | [Operation](../../logging.rs/Operation.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
