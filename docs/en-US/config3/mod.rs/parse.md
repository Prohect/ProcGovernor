# parse function (config3/mod.rs)

Parses v3 config content into a `Config`, collecting every error and warning along the way. It is the module's central entry point and the only consumer of all the private helpers.

## Syntax

```rust
pub fn parse(content: &str, builtins: &Builtins) -> Config
```

## Parameters

`content: &str`

The raw config text, line-oriented per DESIGN_V3.md section 2.

`builtins: &Builtins`

The machine topology built-ins (`pcores`/`ecores`/`all`) used to evaluate cpu expressions and to bound-check the final folded set.

## Return value

`Config`

The parsed result. Even when `errors` is non-empty, a partially-populated `Config` is returned so the caller can report all diagnostics at once rather than stopping at the first problem.

## Remarks

### Statement classification

Each logical line (after `\` and `;` continuation joining) is dispatched by its first character:

- `@` -> [parse_directive](parse_directive.md) (directives).
- `*` -> [parse_alias](parse_alias.md) (alias definitions).
- anything else -> a rule; the parser may extend it across lines to collect a group body or a `:`-continued rule.

The first statement of the file must be `@version = 3`. `parse_directive` and the non-`@` path both enforce this, so a config that starts with an alias or a rule gets a clear error.

### Group and continuation handling

A group header (`name {`...) may span multiple physical lines because newline is a member separator. The main loop keeps pulling lines onto the rule text until `brace_depth` returns to zero, then (if the text ends with `:`) continues onto the next line too. Balance is deliberately checked with a `:` presence probe so a policy body (`a: prime+={ ... }`) that accidentally spans lines without `\` is reported as an unclosed-brace error rather than silently misparsed.

### Duplicate rules: last wins

`name_owner` maps each lowercased name to its most recent rule index in `cfg.rules`. When a name repeats, the parser counts a duplicate, warns, strips that name from the earlier rule (dropping the rule if it becomes empty), and points the name at the new rule. This preserves v2's HashMap-overwrite semantics on a `Vec<Rule>`. A post-loop `retain` removes any rule that lost all its names; the comment notes that `name_owner` is no longer used after this point, so the index shift is safe.

### Strictness categories

- **Hard errors** (`cfg.errors`): unknown key, unknown directive, duplicate key, undefined alias, unparseable value, dangling token, missing `cpus`, an unclosed group or policy body.
- **Soft warnings** (`cfg.warnings`): duplicate rule, `every=0` clamped to 1, empty group, rule with no settings, alias redefined, identical pool cpu sets, and the hysteresis order warning.

### Hysteresis validation

After the loop, `parse` warns when `cfg.constants.entry < cfg.constants.keep`. Because the defaults are the v2 bug-3 pair (entry 0.42 < keep 0.69), the warning fires even for a config with no `@entry`/`@keep` directives - that is intentional, since shipped v2 configs carrying that silent contradiction are exactly what v3 wants to surface.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Depends on | [Builtins](../cpu_expr.rs/Builtins.md), [cpu_expr::eval](../cpu_expr.rs/eval.md) |
| Calls | all private helpers in [README](README.md) |
| Produces | [Config](Config.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Result type | [Config](Config.md) |
| Rule parser | [parse_rule](parse_rule.md) |
| Directive parser | [parse_directive](parse_directive.md) |
| Alias parser | [parse_alias](parse_alias.md) |
| Validate entry point | [validate_file](validate_file.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
