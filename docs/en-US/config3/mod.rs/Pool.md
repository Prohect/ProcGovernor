# Pool struct (config3/mod.rs)

A single tier-1 placement pool (DESIGN_V3.md section 3). One construct covers every prime scenario: the allocation unit is always the physical core, and `ratio` alone carries the placement policy. A rule may carry any number of pools, each declared in order, and later pools cannot see threads already placed by earlier pools.

## Syntax

```rust
#[derive(Debug, Clone)]
pub struct Pool {
    pub on: Vec<(String, Option<ThreadPriority>)>,
    pub cpus: Vec<u32>,
    pub ratio: f64,
    pub n: Option<usize>,
    pub span: usize,
    pub prio: PrioPolicy,
    pub hyst: Option<Hysteresis>,
}
```

## Members

| Member | Type | Description |
|--------|------|-------------|
| `on` | `Vec<(String, Option<ThreadPriority>)>` | Start-module filters, lowercased prefixes, each optionally carrying a `!prio`. Empty means "any thread". |
| `cpus` | `Vec<u32>` | Resolved flat logical indices of the pool's physical cores. Required; must not resolve empty. |
| `ratio` | `f64` | Threads per physical core, `>= 1.0`, default `1.0`. |
| `n` | `Option<usize>` | Explicit thread count; default is `floor(C * ratio)` where `C` is the pool's physical core count. |
| `span` | `usize` | Logical cpus each tier-1 thread is pinned to, dealt from the pool's SMT-transposed ring. `>= 1`; values beyond the pool's logical cpu count are clamped at parse time. |
| `prio` | `PrioPolicy` | Tier-1 priority policy. Default `Boost1`. |
| `hyst` | `Option<Hysteresis>` | Per-pool override; missing components fall back to the globals. `None` means no override. |

## Construction

A `Pool` is built by [parse_pool](parse_pool.md) from a `prime+={ ... }` body. The body keys are `cpus` (required), `on`, `entry`, `keep`, `streak` (shared pool/ideal keys), `ratio`, `n`, `span`, `prio` (pool-only). `cpus` must resolve to a non-empty set, and duplicate keys within one body are hard errors.

## Remarks

### Why physical cores are the allocation unit

The allocation unit is always a physical core, not a logical cpu, and there is no `mode`/`role`/SMT knob. This removes v2's flat model where every selected thread was pinned to the same full cpu set and `n` was hardwired to `m`. Splitting P/E classes is done by the user through `pcores`/`ecores` aliases, so cores in one pool are same-cluster and same-class by construction.

### The ratio/n relationship

Let `C = cpus.len()`. The pool sizes tier 1 to `min(n.unwrap_or(floor(C * ratio)), C * floor(ratio))` threads. `ratio = 1.0` (default) yields one thread per core; `n = 1` yields an exclusive single thread (the main/render use case); an integer ratio yields exactly `k` threads per core round-robin; a fractional ratio yields a hard tier of `k` per core plus floaters at original priority. `n=` survives as a key because `ratio >= 1` cannot express "fewer threads than cores".

### Span: logical, not physical

`span` counts logical cpus per tier-1 thread, dealt from the pool's SMT-transposed ring. With SMT on, a `span = 2` thread lands on two *different* physical cores whenever the ring allows, giving full-core capacity rather than two hyperthreads of one core. Span is clamped to the pool's logical cpu count at parse time with a warning instead of a hard error, because a config that asks for a span wider than the pool can deal is still meaningful - just narrower than requested.

### Pool interaction (design 3.2)

Pools in one rule pick in declaration order. A global core ledger records core ownership across all processes: a pool claims only its tier-1 placement footprint (`min(n*span, ...)` worth, lowest-first), never its whole declared set, so later pools that share the set are not starved. Overlapping pool cpu sets are therefore legal and intended (ordered carve-out); the only load-time warning is for two pools in one rule resolving *identical* sets, the likely copy-paste accident.

### More than 64 cpus

Unlike the legacy hex-mask format (capped at 64 logical cpus), a pool's `cpus` set is a resolved flat index list, so it is processor-group-agnostic. On systems above 64 logical cpus, express cores as `pcores`/`ecores`/`all` algebra or explicit ranges; the parser validates the final folded set against the machine's logical cpu count.

## Requirements

| | |
|---|---|
| Module | `src/config3/mod.rs` |
| Created by | [parse_pool](parse_pool.md) |
| Owned by | [Rule](Rule.md)'s `pools` vector |
| Depends on | [PrioPolicy](PrioPolicy.md), [Hysteresis](Hysteresis.md), [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Platform | Windows |

## See Also

| Topic | Link |
|-------|------|
| Module overview | [README](README.md) |
| Pool builder | [parse_pool](parse_pool.md) |
| Owning rule | [Rule](Rule.md) |
| Tier-1 priority policy | [PrioPolicy](PrioPolicy.md) |
| Hysteresis values | [Hysteresis](Hysteresis.md) |
| v2->v3 migration of the prime field | [../migrate.rs/translate_prime](../migrate.rs/translate_prime.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
