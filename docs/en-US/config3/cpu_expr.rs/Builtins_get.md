# Builtins::get method (cpu_expr.rs)

Looks up a built-in by name and returns a reference to its index list, or `None` if the name is not a built-in.

## Syntax

```rust
pub fn get(&self, name: &str) -> Option<&Vec<u32>>
```

## Parameters

`name: &str`

The candidate built-in name - `pcores`, `ecores`, or `all`.

## Return value

`Option<&Vec<u32>>` - the matching list, or `None` for any other name.

## Remarks

### Used for built-in resolution in eval_term

`eval_term` calls `get` to resolve a bare identifier to a list. Because `get` returns `None` for non-built-ins, `eval_term` falls through to hex-mask and range parsing, so `pcores` resolves to the built-in while `0-7` and `*alias` take their own paths.

### Name is taken as-is

`get` does not lowercase its argument; it matches exactly. The caller (`eval_term`) lowercases the term before calling, so an expression written `PCORES` still resolves. Keeping `get` case-sensitive and normalizing at the call site makes the lookup trivial and the reserved-name check explicit.

### Relationship to is_builtin_name

`is_builtin_name` is the static predicate (does not need an instance) and is used to reject alias collisions. `get` is the instance method that actually fetches a value. They share the same fixed name set, kept in sync by the three arms of each function.

## Requirements

| | |
|---|---|
| Module | `src/config3/cpu_expr.rs` |
| Called by | [eval_term](eval_term.md) |
| Depends on | [Builtins](Builtins.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Owning struct | [Builtins](Builtins.md) |
| Reserved-name predicate | [is_builtin_name](Builtins_is_builtin_name.md) |
| Single-term evaluation | [eval_term](eval_term.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
