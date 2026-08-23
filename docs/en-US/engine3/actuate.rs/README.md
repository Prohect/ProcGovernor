# actuate module (ProcGovernor)

The `actuate` module is the "do" half of the engine3 decide/do split. It takes the decisions produced by [select.rs](../select.rs/README.md) - a pool's placements and its demote diff - and executes them against live Windows thread handles. For each placement it computes the desired CPU-set id list, opens the thread's write handle, applies the CPU set via `SetThreadSelectedCpuSets`, and optionally adjusts a tier-1 thread's priority via `SetThreadPriority`. The applied result is recorded in [PidState::placed](../stats.rs/PidState.md), which is what makes the next loop's keep-pass a pure in-memory comparison with zero syscalls. Threads that fell out of selection are demoted back to the default CPU set and their original priority is restored.

Actuation keeps three invariants: `placed` is updated only after a successful `SetThreadSelectedCpuSets` (a failed pin is retried next loop instead of being assumed applied); the original thread priority is captured once at first touch and is the single restore target on demote and on tier1-to-tier2 transitions; and a priority that fails to set is still recorded as applied because the failure is almost always persistent access rights, and retrying it every loop would break the zero-syscall keep-pass.

## Functions

| Name | Description |
|------|-------------|
| [apply_pool](apply_pool.md) | Executes one pool's placements: applies CPU sets, applies optional tier-1 priority, and records `placed`. Skips threads already matching their desired placement (keep-pass). |
| [apply_demotes](apply_demotes.md) | Executes one pool's demote diff: clears a thread's selected CPU set and restores its original priority. |
| [desired_ids](desired_ids.md) | Computes the desired CPU-set logical index list for a placement (tier 1 pins its dealt slots, tier 2 floats over all free cores). |
| [write_handle](write_handle.md) | Returns the thread's write `HANDLE`, preferring full set access then limited. |
| [read_handle](read_handle.md) | Returns the thread's read `HANDLE`, preferring full query access then limited. |
| [prio_desc](prio_desc.md) | Renders a human-readable priority target for dry-run lines without any syscall. |

## See Also

| Topic | Link |
|-------|------|
| Decision core (producer) | [select.rs](../select.rs/README.md) |
| Placement types | [Tier](../select.rs/Tier.md), [FreeCore](../select.rs/FreeCore.md) |
| Engine state | [stats.rs](../stats.rs/README.md) |
| Placement record | [Placed](../stats.rs/Placed.md) |
| Orchestrator | [mod.rs](../mod.rs/README.md) |
| CPU-set id conversion | [cpusetids_from_indices](../../winapi.rs/cpusetids_from_indices.md), [indices_from_cpusetids](../../winapi.rs/indices_from_cpusetids.md) |
| Thread handle | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |
| Priority type | [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Operation enum | [Operation](../../logging.rs/Operation.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
