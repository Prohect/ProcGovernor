# Engine::touch_alive method (engine3/stats.rs)

Marks an existing pid alive without creating state. It is `set_alive` without the `or_insert_with(PidState::new)`: non-grade loops must not invent state for pids that were never applied, mirroring v2's guarded `set_alive`.

## Syntax

```rust
pub fn touch_alive(&mut self, pid: u32)
```

## Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `pid` | `u32` | Process id to mark alive. |

## Return value

This method returns `()`. Effects are in the pid's `alive` flag, if the pid exists.

## Remarks

`touch_alive` is the conservative counterpart to `set_alive`. If the pid already has a `PidState`, it sets `alive = true`; if not, it does nothing. This is the guard that prevents a non-governing path from allocating state for a process that was never configured -- allocating it would later cause `drop_process_by_pid` to tear down a pid the engine never acted on, and would also leak a state slot for a process not under a v3 rule.

It is used by paths that only need to note "this pid still lives" for the liveness sweep but that should not create bookkeeping, so the engine's per-pid map stays proportional to the pids it actually governs.

The distinction between the two markers is intentional and worth keeping straight:

| Method | Creates state? | Use case |
|--------|---------------|----------|
| `set_alive` | Yes | Governing paths (`apply_rule`) that will touch pool/streak/track state. |
| `touch_alive` | No | Non-governing paths that only renew liveness, so no state is invented. |

## Requirements

| | |
|---|---|
| **Module** | `src/engine3/stats.rs` |
| **Callers** | Non-grade paths in `main.rs`/other modules |
| **Dependencies** | [PidState](PidState.md) |

## See Also

| Topic | Link |
|-------|------|
| Owner struct | [Engine](Engine.md) |
| Creating counterpart | [Engine::set_alive](Engine_set_alive.md) |
| Liveness sweep | [Engine::reset_alive](Engine_reset_alive.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
