# prio_field function (migrate.rs)

Translates one v2 priority field (`prio`, `io`, `mem`) into a v3 `key=value` string, dropping unknown values with a warning.

## Syntax

```rust
fn prio_field(key: &str, value: &str, none: bool, line_no: usize, warnings: &mut Vec<String>) -> Option<String>
```

## Parameters

`key: &str`

The field name, e.g. `prio`, `io`, or `mem`.

`value: &str`

The raw v2 priority token.

`none: bool`

Whether the token's `from_str` mapped it to the `None` variant (i.e. the value is not a recognized priority).

`line_no: usize`

Used in the warning.

`warnings: &mut Vec<String>`

The migration warning buffer.

## Return value

`Option<String>`:

- `Some("key=value")` when the value is a recognized priority.
- `None` when the value is empty/`none` (a no-op, unproblematic) or unknown (warned and dropped).

## Remarks

### Why unknown values are dropped

v2's priority `from_str` maps anything unrecognized to the `None` variant and issued a warning, so the effective setting was "no change". Emitting a bogus `prio=hig` into a v3 file would be a hard error, because v3 strictness rejects unknown priorities. Dropping the value preserves v2's behavior (no change) and the warning keeps the user informed.

### Why literal `none` is dropped silently

An explicit `none` means "do not change this priority", which is exactly v3's default/absent case. Omitting the key is therefore faithful and requires no warning - emitting `prio=none` would be redundant noise that the v3 parser would just ignore.

### The `none` parameter is the caller's decision

The caller computes `none` as `SomeKind::from_str(value) == SomeKind::None`. This is the same "was that really none?" probe used by `parse_prio` in the v3 parser, but here the decision is made ahead of time and passed in, so `prio_field` stays generic across the three priority kinds without a `from_str` closure.

## Requirements

| | |
|---|---|
| Module | `src/config3/migrate.rs` |
| Used by | [translate_fields](translate_fields.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Field mapper | [translate_fields](translate_fields.md) |
| Strict v3 counterpart | [../mod.rs/parse_prio](../mod.rs/parse_prio.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
