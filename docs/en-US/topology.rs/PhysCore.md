# PhysCore struct (topology.rs)

One physical core as observed by the operating system. A `PhysCore` records which flat logical cpus belong to the same physical core (its SMT sibling set), the efficiency class the OS reported, the derived P/E label, and the processor group the core lives in. This is the atomic unit the v3 pool model allocates against: selection and placement are physical-core granular, not logical-cpu granular.

## Syntax

```rust
#[derive(Clone, Debug)]
pub struct PhysCore {
    pub logical_indices: Vec<u32>,
    pub efficiency_class: u8,
    pub class: CoreClass,
    pub group: u16,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `logical_indices` | `Vec<u32>` | Flat logical indices of this core's SMT siblings. One element when HT is off, two when on, always sorted ascending. |
| `efficiency_class` | `u8` | The raw `EfficiencyClass` value from the `RelationProcessorCore` relation. Kept alongside the derived `class` so the report can show the OS value and so callers can distinguish tiers within the `E` bucket. |
| `class` | `CoreClass` | `P` if `efficiency_class` is the machine-wide maximum, otherwise `E`. |
| `group` | `u16` | The processor group id this core belongs to. Needed to reconstruct a processor number (group + index) for group-aware affinity APIs. |

## Remarks

- `logical_indices` is a `Vec` rather than a fixed array because the sibling count is a property of whether Hyper-Threading is enabled, which is unknown at compile time. The vector is sorted so the first element is a stable sort key for the whole machine; [finish](finish.md) uses it to order `cores`.
- `group` must be stored per core. On machines with 64 or fewer logical cpus there is a single group (id 0), but beyond that Windows splits processors into numbered groups whose affinity masks and processor numbers only make sense within their group. Flat logical indices alone are the config-facing identity, but they do not encode the group a core belongs to; keeping `group` lets consumers hand this to group-aware calls such as `SetThreadIdealProcessorEx` without re-deriving it.
- `efficiency_class` and `class` are both retained on purpose. The raw `efficiency_class` is what `-topology` prints and what a multi-tier chip needs to distinguish several efficiency buckets; the derived two-value `class` is what the v3 built-ins and pool selection consume. Collapsing to one or the other would make one consumer wrong.
- `PhysCore` is a plain data carrier with no behavior; `Clone`/`Debug` are derived for easy aggregation and reporting. It is `pub` because callers outside the module (the pool engine and cpu-expr parser) iterate `Topology::cores`.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Produced by** | [finish](finish.md) |
| **Stored in** | [Topology](Topology.md)`.cores` |
| **Dependencies** | [CoreClass](CoreClass.md) |
| **Consumed by** | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [indices_of](Topology_indices_of.md), [print_report](print_report.md) |
| **Win32 API** | None (populated from `SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX`, see [detect_cores](detect_cores.md)) |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Enclosing result | [Topology](Topology.md) |
| Label carried by the core | [CoreClass](CoreClass.md) |
| Where the core is populated | [detect_cores](detect_cores.md) |
| Where the machine-wide label is assigned | [finish](finish.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
