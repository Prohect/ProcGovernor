# IdealAssign struct (engine3/ideal.rs)

One applied ideal hint. It records the CPU currently hinted (as a flat logical index) and the OS ideal the thread had at first touch, which is the exact value restored when the hint is released.

## Syntax

```rust
#[derive(Debug, Clone, Copy)]
pub struct IdealAssign {
    pub cur_flat: u32,
    pub prev_group: u16,
    pub prev_number: u8,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `cur_flat` | `u32` | Flat logical CPU index currently assigned as the thread's ideal. |
| `prev_group` | `u16` | Processor group of the thread's OS ideal before the first assignment (the restore target). |
| `prev_number` | `u8` | Processor number within `prev_group` before the first assignment (the restore target). |

## Remarks

### Why store `(prev_group, prev_number)` rather than a flat index

A release must restore the exact `PROCESSOR_NUMBER` the OS gave before the first assignment. Storing only a flat index would require re-mapping it to a `(group, number)` through `gn_to_flat`, which is redundant and could be lossy if the CPU-set enumeration changes. Capturing the OS ideal once at first touch and replaying it on demote is exact and cheap.

### `cur_flat` is the keep-pass comparison key

[apply_ideal](apply_ideal.md) uses `cur_flat` to implement the zero-syscall keep-pass: when the decision wants the same `(tid, flat)` that is already recorded, the thread is skipped without touching the OS. Keeping a flat index here (rather than a group/number pair) makes that comparison a direct integer equality with the rule's flat CPU list.

### Copy semantics

`IdealAssign` derives `Copy`, so it can be embedded in the per-rule `HashMap<u32, IdealAssign>` inside [PidState::ideal_assigned](../stats.rs/PidState.md) and copied out each loop without cloning. The per-rule map is taken out of `PidState` by `apply_ideal` to satisfy the borrow checker and re-inserted after the rule is processed.

## Requirements

| | |
|---|---|
| **Module** | `engine3::ideal` (`src/engine3/ideal.rs`) |
| **Stored in** | [PidState::ideal_assigned](../stats.rs/PidState.md) |
| **Used by** | [decide_ideal](decide_ideal.md), [apply_ideal](apply_ideal.md), [assign_one](assign_one.md) |

## See Also

| Topic | Link |
|-------|------|
| Decision computation | [decide_ideal](decide_ideal.md) |
| Decision execution | [apply_ideal](apply_ideal.md) |
| Single-assignment helper | [assign_one](assign_one.md) |
| Engine state | [PidState](../stats.rs/PidState.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
