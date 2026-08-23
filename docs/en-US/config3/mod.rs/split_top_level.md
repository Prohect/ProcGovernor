# split_top_level function (config3/mod.rs)

Splits a string on a separator character only at brace/paren depth zero. It is how the parser walks a rule's fields and a policy body's key=value parts without mistaking separators inside a `{...}` or `(...)` group.

## Syntax

```rust
fn split_top_level(s: &str, sep: char) -> Vec<&str>
```

## Parameters

`s: &str`

The text to split, with comments already stripped.

`sep: char`

The separator character, e.g. `;` for a rule's field list.

## Return value

`Vec<&str>` - the substrings between top-level `sep` occurrences, including any trailing empty segment.

## Remarks

### Why not a plain `split`

A rule line can contain `;` inside a policy body: `game.exe: aff=all; prime+={ n=1; cpus=pcores }`. A naive `split(';')` would break the pool body apart. Tracking `{`/`(` depth means the `;` between `n=1` and `cpus=pcores` is ignored because it sits inside braces, while the `;` that separates fields at the rule level is honored.

### Trailing empty segments are kept but ignored by callers

The final element after the last `sep` is always pushed, even if empty. The callers that matter ([parse_rule](parse_rule.md) for fields, [parse_pool](parse_pool.md) and [parse_ideal](parse_ideal.md) for body parts) trim each part and skip empties, so the leading/trailing empties from a `a;b;` style do not produce errors.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Used by | [parse_rule](parse_rule.md), [parse_pool](parse_pool.md), [parse_ideal](parse_ideal.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Top-level char finder | [find_top_level](find_top_level.md) |
| Rule parser | [parse_rule](parse_rule.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
