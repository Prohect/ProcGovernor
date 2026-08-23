# parse_prio function (config3/mod.rs)

A strict priority parser used for `prio`, `io`, `mem`, `on=!prio`, and pool `prio`. It rejects any value the underlying `from_str` maps to the `None` variant unless the value literally spells `none`.

## Syntax

```rust
fn parse_prio<T: PartialEq>(value: &str, from_str: fn(&str) -> T, none: T) -> Result<T, String>
```

## Parameters

`value: &str`

The raw priority token.

`from_str: fn(&str) -> T`

The priority enum's `from_str`, which maps unknown inputs to its `None`/primal variant.

`none: T`

That `None` variant, so the function can detect "was this an explicit none or a fallback?".

## Return value

`Result<T, String>`:

- `Ok(T)` when `value` parses (or literally equals `none`).
- `Err(msg)` when `from_str(value)` equals `none` but `value` does not spell `none`.

## Remarks

### Why this exists

Every priority enum in `priority.rs` implements `from_str` by mapping anything unrecognized to its `None` variant. This is forgiving for the engine (which treats `None` as "no change"), but for a strict parser it is a trap: a typo like `prio=hig` would silently become `None` and the user would get no error and no effect. `parse_prio` closes that hole by checking whether the returned variant is `none` while the input was not literally `none`.

### Case handling

The "is it really none?" check is case-insensitive (`eq_ignore_ascii_case`), so `NONE`, `None`, and `none` all pass as explicit "no priority". `from_str` itself is generally lowercase-expecting; the check deliberately mirrors that with an ASCII case-insensitive compare.

### Reused across all priority kinds

The same generic works for process, IO, memory, and thread priorities. It is what lets pool `prio=time critical` become `PrioPolicy::Explicit(TimeCritical)` while `prio=whatever` becomes a hard error naming the value.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Called from | [parse_field](parse_field.md), [parse_on](parse_on.md), [parse_pool](parse_pool.md) |
| Generic over | ProcessPriority, IOPriority, MemoryPriority, ThreadPriority |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Field parser | [parse_field](parse_field.md) |
| Module filter parser | [parse_on](parse_on.md) |
| Pool parser | [parse_pool](parse_pool.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
