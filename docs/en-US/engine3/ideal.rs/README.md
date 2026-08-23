# ideal module (ProcGovernor)

The `ideal` module implements the DESIGN_V3 section 4 ideal-processor rules. Unlike pool pins, which impose a hard scheduler constraint through CPU sets, an ideal hint is a soft preference: `SetThreadIdealProcessorEx` nudges the Windows dispatcher's first choice while leaving the thread free to move. It is the right tool when a process may keep its freedom but should prefer certain cores, for example a preferred core inside a pool-pinned set. The module holds the ideal-specific halves of the decide/do split: [decide_ideal](decide_ideal.md) computes which `(tid, flat cpu)` hints to apply and which incumbents to release, and [apply_ideal](apply_ideal.md) executes that decision.

The critical engineering choice is group awareness. The flat logical CPU index is mapped to a `(group, number)` pair through the CPU-set enumeration ([flat_to_gn](flat_to_gn.md) / [gn_to_flat](gn_to_flat.md)), so on multi-processor-group systems hints are steered to the correct group. This fixes v2 bug 4, which hardcoded processor group 0 and steered every thread there regardless of the group it actually belonged to.

## Structs

| Name | Description |
|------|-------------|
| [IdealAssign](IdealAssign.md) | One applied ideal hint: the currently hinted flat CPU and the OS ideal captured at first touch (the demote restore target). |

## Functions

| Name | Description |
|------|-------------|
| [decide_ideal](decide_ideal.md) | Pure decision: which `(tid, flat cpu)` hints to apply and which incumbents to release. |
| [apply_ideal](apply_ideal.md) | Executes an ideal rule's decision with a zero-syscall keep-pass for unchanged hints. |
| [flat_to_gn](flat_to_gn.md) | Maps a flat logical CPU index to its `(group, number)` via the CPU-set enumeration. |
| [gn_to_flat](gn_to_flat.md) | Inverse of `flat_to_gn`: maps a `(group, number)` back to a flat logical index. |
| [assign_one](assign_one.md) | Applies one hint and records it in the assigned map. |
| [read_handle](read_handle.md) | Returns a thread's read `HANDLE`, preferring full query access then limited. |
| [write_handle](write_handle.md) | Returns a thread's write `HANDLE`, preferring full set access then limited. |

## See Also

| Topic | Link |
|-------|------|
| Decision core (producer) | [select.rs](../select.rs/README.md) |
| Engine state (holds `ideal_assigned`) | [stats.rs](../stats.rs/README.md) |
| Orchestrator | [mod.rs](../mod.rs/README.md) |
| Ideal-processor wrappers | [get_thread_ideal_processor_ex](../../winapi.rs/get_thread_ideal_processor_ex.md), [set_thread_ideal_processor_ex](../../winapi.rs/set_thread_ideal_processor_ex.md) |
| CPU-set enumeration map | [cpuset_group_and_indices](../../winapi.rs/README.md) |
| Operation enum | [Operation](../../logging.rs/Operation.md) |
| Thread handle | [ThreadHandle](../../winapi.rs/ThreadHandle.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
