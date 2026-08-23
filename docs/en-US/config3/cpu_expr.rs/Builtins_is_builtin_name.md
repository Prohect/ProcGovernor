# Builtins::is_builtin_name method (cpu_expr.rs)

Tests whether a name is one of the reserved built-ins.

## Syntax

```rust
pub fn is_builtin_name(name: &str) -> bool
```

## Parameters

`name: &str`

The candidate name.

## Return value

`bool` - `true` for `pcores`, `ecores`, or `all`; `false` otherwise.

## Remarks

### Used to reject aliasing a built-in

`parse_alias` calls this before accepting an alias definition: if a user writes `*all = ...`, the alias collides with a built-in name and is a hard error. This keeps the built-ins from being shadowed, which would otherwise silently change the meaning of every later `all` reference.

### Case sensitivity

`is_builtin_name` is case-sensitive. The caller normalizes: `parse_alias` lowercases the alias name before checking, so a user cannot bypass the collision by spelling `*All`. Keeping the predicate exact means the built-in set is unambiguous.

### Why a standalone set of three

Only three names are built-ins, matching the three topology-derived lists in `Builtins`. This is a deliberately small, fixed vocabulary; everything else is either a user alias or a literal range.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [parse_alias](../mod.rs/parse_alias.md) |
| Associated with | [Builtins](Builtins.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Owning struct | [Builtins](Builtins.md) |
| Lookup | [get](Builtins_get.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
