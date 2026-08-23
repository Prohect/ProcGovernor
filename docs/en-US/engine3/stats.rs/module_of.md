# module_of function (engine3/stats.rs)

A convenience that resolves a thread's start address to a lowercased module string, used by the pool and ideal `on=` filters and by log lines. It wraps `resolve_address_to_module` and normalizes the result to lowercase so prefix matching is case-insensitive.

## Syntax

```rust
pub fn module_of(pid: u32, ts: &TidState) -> String
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Target process id. |
| `ts` | `&TidState` | The thread whose `start_address` is resolved. |

## Return value

`String` -- the lowercased `name.dll+0xOFFSET` form of the thread's start module, or an empty string if the address is unresolved (0).

## Remarks

The lowercasing is the load-bearing part. `resolve_address_to_module` returns a module name like `engine.dll+0x1234`; the filters and log lines compare on a lowercased prefix (`module.starts_with(prefix)`). Lowercasing here means the caller never has to remember whether the pool `on=` was written `engine.dll` or `Engine.DLL` -- the config parser stores filters lowercase and this function produces lowercase, so the match is always case-insensitive.

`ts.start_address` is the module-relative entry point resolved once and cached at first handle open (in `prefetch_cycles`), so `module_of` never re-resolves per loop -- the module cache is dropped and refreshed once per iteration by `apply_rule`.

The empty-string case matters in `apply_rule`: when no pool/ideal filters on modules, `needs_modules` is `false`, and `module_of` is not even called; the `(tid, delta, module)` tuple is built with an empty module string instead, skipping the module-list walk for processes with no module filter.

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | `engine3::apply_rule` |
| **Callees** | `resolve_address_to_module` |
| **Dependencies** | [TidState](TidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [stats.rs](README.md) |
| Resolves addresses | [resolve_address_to_module](../../winapi.rs/resolve_address_to_module.md) |
| Filter consumer | [build_candidates](../select.rs/build_candidates.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
