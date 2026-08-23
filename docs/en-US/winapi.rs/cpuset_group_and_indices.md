# cpuset_group_and_indices function (winapi.rs)

Returns one `(group, logical_processor_index)` pair for every CPU set entry, in the order the operating system enumerates them. The position in the returned vector is the flat logical index that the rest of ProcGovernor already uses for CPU pinning, affinity masks, and user-facing CPU specs. This lets callers convert a flat index to a Windows `PROCESSOR_NUMBER` (group + number) and back without re-querying `GetSystemCpuSetInformation`.

## Syntax

```rust
pub fn cpuset_group_and_indices() -> Vec<(u16, u8)>
```

## Parameters

None.

## Return value

`Vec<(u16, u8)>` - One tuple per CPU set entry:

- `u16` - The processor group number (Windows group index, e.g. `PROCESSOR_NUMBER::Group`).
- `u8` - The logical processor index within that group (e.g. `PROCESSOR_NUMBER::Number`).

The `Vec` itself is index-addressed: element `i` corresponds to flat logical index `i`, so `cpuset_group_and_indices()[flat]` yields the `(group, logical_processor_index)` pair that `SetThreadIdealProcessorEx` / `GetThreadIdealProcessorEx` expect. Returns an empty vector if the system CPU set topology could not be enumerated (for example on very old Windows versions that do not support CPU sets).

## Remarks

### Why this mapping exists

Windows CPU set APIs operate on opaque CPU Set IDs (`CpuSetData::id`), while thread and process ideal-processor APIs operate on `PROCESSOR_NUMBER { Group, Number }`. Meanwhile the rest of ProcGovernor reasons about CPUs by *flat logical index* - the position in the `GetSystemCpuSetInformation` enumeration. Before this function existed, callers had to either re-run topology enumeration themselves or keep a private copy of the mapping.

`cpuset_group_and_indices` closes that gap once: it reads the cached CPU set topology and projects each entry onto the flat index space that the cpuset conversion helpers and the v3 CPU-spec built-ins (`pcores` / `ecores`) already use. Topology detection joins `RelationProcessorCore` `(group, mask bit)` pairs onto that space through this mapping instead of re-enumerating, so the built-ins stay index-compatible with pre-existing aliases and configuration files.

### How it works

- It acquires the lock on the module's internal CPU set topology cache and copies the `group` and `logical_processor_index` from each [CpuSetData](CpuSetData.md) entry.
- The lock is held only for the duration of the copy; the returned `Vec` is owned by the caller, so the cache can be released immediately afterward.
- Populating the cache happens lazily on first access, so the first call pays the `GetSystemCpuSetInformation` cost and every later call is a `Mutex`-protected read.

### Multi-group caveat

The `logical_processor_index` is only unique *within* a group and resets to `0` at the start of each group. The flat index (the vector position) is unique across groups. The two are equal only on single-group (typical consumer) systems. Callers that build processor specs (ideal processor, affinity) must use the `(group, logical_processor_index)` pair returned here rather than treating `logical_processor_index` alone as a global index. See the related note in [CpuSetData](CpuSetData.md).

## Requirements

| | |
|---|---|
| **Module** | `src/winapi.rs` |
| **Callers** | `src/topology.rs` (built-in cpu-spec detection), `src/engine3/ideal.rs` (`flat_to_gn` / `gn_to_flat`), `src/bin/pg_worker.rs` |
| **Callees** | The module's internal CPU set topology cache (see [CpuSetData](CpuSetData.md)) |
| **Dependencies** | `CpuSetData`, `SYSTEM_CPU_SET_INFORMATION` (windows crate) |
| **Win32 API** | None directly; consumes cached data from [GetSystemCpuSetInformation](https://learn.microsoft.com/en-us/windows/win32/api/systeminformationapi/nf-systeminformationapi-getsystemcpusetinformation) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [winapi.rs](README.md) |
| CPU set cache entry | [CpuSetData](CpuSetData.md) |
| Set ideal processor (group/number) | [set_thread_ideal_processor_ex](set_thread_ideal_processor_ex.md) |
| Get ideal processor (group/number) | [get_thread_ideal_processor_ex](get_thread_ideal_processor_ex.md) |
| Ideal-processor module caller | `src/engine3/ideal.rs` |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
