# print_report function (topology.rs)

Implements the `-topology` mode output: a per-core table of the detected topology plus the evaluated v3 built-ins `pcores` / `ecores` / `all` in cpu-spec syntax, so users can paste those values straight into a config.

## Syntax

```rust
pub fn print_report()
```

## Parameters

None.

## Return value

None (`()`). Everything is emitted through the module `log!` macro; the function has no result to report.

## Remarks

- Why `log!` rather than `println!`: all ProcGovernor output flows through the service logger so it lands in the log file consistently and is gated by the same verbosity as other diagnostics. The CLI toggles into this mode, it does not bypass logging.
- Detection is run here via [Topology::detect](Topology_detect.md), so the report always reflects a complete, never-panicking result.
- The table columns are core id, processor group, sibling logical indices, raw efficiency class, and the derived P/E label. The raw `efficiency_class` is shown alongside the label because the label is the machine-wide maximum comparison, and seeing the raw value is what lets a user understand why a core was labelled the way it was.
- Core ids are the indices into `topo.cores`, which is sorted by first logical sibling in [finish](finish.md). That sort is what makes the ids stable across runs.
- `format_cpu_indices` (in config.rs) renders the sibling lists as compact cpu-spec ranges. For the built-in summary, the code cannot reuse it directly on an empty set: `format_cpu_indices` renders an empty set as `"0"`, which is the v2 "don't modify" sentinel and would be misread by a v3 config as logical cpu 0. So the local `fmt` closure substitutes `"(empty)"` for an empty value, which is exactly what `ecores` becomes on a homogeneous machine.
- The built-ins are printed as `pcores = ...`, `ecores = ...`, `all = ...`, each a valid v3 cpu expression, so the whole block can be copied into a config as aliases or replacements for hand-written lists.

## Requirements

| | |
|---|---|
| **Module** | `src/topology.rs` |
| **Callers** | CLI dispatch when the `-topology` flag is present |
| **Callees** | [Topology::detect](Topology_detect.md), [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [all](Topology_all.md), [format_cpu_indices](../config.rs/format_cpu_indices.md), `log!` |
| **Privileges** | None |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [topology.rs](README.md) |
| Detection entry point | [detect](Topology_detect.md) |
| Built-ins printed | [pcores](Topology_pcores.md), [ecores](Topology_ecores.md), [all](Topology_all.md) |
| Formatting helper | [format_cpu_indices](../config.rs/format_cpu_indices.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
