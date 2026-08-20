# ProcGovernor v3 Design (Final)

This document is the authoritative spec for the v3 rewrite. It exists so that
implementation can proceed step by step without relying on chat history.
Every design decision here records WHY it was made, not just what it is.

Scope priority: ProcGovernor optimizes thread latency by isolation,
realtime-style, primarily for games and latency-sensitive interactive apps.
Compiler/toolchain processes remain expressible with basic fields but no pool
engineering effort is spent on them.

## 1. Why the rewrite (short)

- v2 config = 10 positional colon fields + several per-field mini-languages.
  Adding a field is a breaking change (v1->v2 proved it). The `@` char has two
  unrelated meanings. Aliases must be hand-enumerated per machine and per
  HyperThreading state.
- v2 prime model pins every selected thread to the same full cpu set, with
  slot count hardwired to the cpu count (n == m always). It cannot express
  "main thread owns one physical core" nor "n hot threads over m cores".
- Known v2 bugs to fix during the rewrite (do not port them):
  1. `scheduler.rs`: when one process has zero cycle deltas,
     `update_active_streaks` resets streaks of ALL processes, not just that pid.
  2. `apply.rs` `apply_prime_threads`: comment says previously-pinned threads
     are re-included as candidates, but the condition tests
     `pinned_cpu_set_ids.is_empty()` (inverted) - it appends never-pinned
     threads instead.
  3. `config.rs` defaults keep=0.69 > entry=0.42 contradict the shipped config
     (keep=0.22 < entry=0.30). Hysteresis requires entry >= keep (harder to
     enter than to stay). v3 validates this.
  4. `apply.rs` ideal processor paths hardcode processor group 0 and track
     claimed cores by Number only. Broken on >64 logical cpu systems.

## 2. Config v3 syntax

Line-oriented DSL. One statement per line. Keyed fields instead of positional
fields: omission means default, so no `0`/`none` placeholders and adding keys
is never a breaking change. Strict parsing: unknown key, unknown alias,
unparseable value, or dangling token is a hard error with a line number -
nothing silently degrades to a no-op.

### 2.1 Reserved characters (complete list)

| Char | Where valid            | Meaning                                        |
|------|------------------------|------------------------------------------------|
| `#`  | anywhere               | comment to end of line                         |
| `@`  | line start only        | directive: `@entry = 0.30`                     |
| `*`  | line start / cpu expr  | alias define (`*p = ...`) / reference (`*p`)   |
| `=`  | anywhere               | `key = value`                                  |
| `+=` | rule fields            | add a policy: `prime+={...}`, `ideal+={...}`   |
| `:`  | once per rule          | separates process name(s) from fields (`}:` groups) |
| `;`  | rules and policies     | field separator                                |
| `{` `}` | two contexts        | group member list (line level); policy body (field level) |
| `(` `)` | cpu expr only       | literal cpu list: `(0,1,4-6)`                  |
| `,`  | lists                  | item separator (members, cpus, modules)        |
| `+` `-` | cpu expr only       | set union / subtraction                        |
| `!`  | module item            | `module.dll!above normal` per-module thread priority |
| `\`  | end of line            | line continuation                              |

Removed v2 mini-languages (each maps to a plain v3 construct):
`?N`/`??N` tracking prefixes -> `track=N` field; `@` cpuset reset-ideal flag ->
`reset_ideal=true` field; `@` module-prefix separator -> `on=` key; `*a*b`
segment chaining -> repeated `prime+=`/`ideal+=`. Hex masks (`0xFF`) stay valid
anywhere a cpu spec is read.

### 2.2 Statements

1. Directive: `@name = value`. Recognized: `@version = 3` (required on the
   first non-comment line; selects the v3 parser), `@entry`, `@keep`,
   `@streak` (global hysteresis defaults: f64, f64, u8).
2. Alias: `*name = cpu_expr`.
3. Rule: `name: field; field; ...` where field is `key=value` or a policy add.
   Fields are order-free and all optional.
4. Group: `[label] { member, member, ... } : field; field; ...`
   Members are comma or newline separated. The label is documentation only.
5. Statement joining: a line whose first non-space char is `;` implicitly
   continues the previous rule's field list (this is the preferred wrapping
   style, see 2.5); a trailing `\` also continues. A logical line ending
   with `:` (e.g. right after a group's `}`) continues onto the next line.
6. Duplicate `key=value` keys within one rule or policy body are hard errors
   (silent last-wins hides paste errors). A duplicate rule for the same
   process name is a warning; the name moves to the later rule (last wins).

### 2.3 CPU expressions

cpu_expr = terms combined with `+` (union) and `-` (subtraction), left assoc.
A term is one of:

- `*alias`          - reference to a previously defined alias
- `pcores`          - built-in: logical indices of all P-core physical cores
- `ecores`          - built-in: logical indices of all E-core physical cores
- `all`             - built-in: every logical cpu
- `0-7`             - inclusive range
- `5`               - single cpu index (NOT a bitmask)
- `(0,1,4-6)`       - parenthesized list of singles/ranges
- `0xFF`            - legacy hex bitmask (<=64 cpus)

Rules:
- If an expression uses `+` or `-`, literal lists MUST be parenthesized,
  so `-` never reads as both range-dash and subtraction. Disambiguation:
  `-` is a range dash iff a digit sits immediately on both sides (`0-7`),
  otherwise it is subtraction (`pcores - 5` is legal).
- Indices beyond the machine's logical cpu count are hard errors, checked on
  the final folded set (so `all - (20,21)` is legal but `25` alone is not).
  Built-ins make most hardcoded numbers unnecessary; typos should not be
  silent.

Built-ins are computed from detected machine topology (section 5), which makes
configs portable across CPUs and across HT on/off states - the v2 alias zoo
and the HT-on/HT-off comment blocks die here.

### 2.4 Rule keys

Process level:

| Key           | Type        | v2 field it replaces       |
|---------------|-------------|----------------------------|
| `prio`        | process pri | priority                   |
| `job`         | cpu_expr    | job_affinity               |
| `aff`         | cpu_expr    | affinity                   |
| `set`         | cpu_expr    | cpuset                     |
| `reset_ideal` | bool        | `@` prefix on cpuset field |
| `io`          | io pri      | io_priority                |
| `mem`         | mem pri     | memory_priority            |
| `every`       | u32 >= 1    | grade                      |
| `track`       | u32         | `?N` (exit report top-N)   |

Thread level (repeatable):

- `prime+={ ... }` - a pool (section 3)
- `ideal+={ ... }` - an ideal-processor hint rule (section 4)

Priority vocabularies (unchanged from v2):
process `prio`: none idle "below normal" normal "above normal" high "real time";
thread prio: none idle lowest "below normal" normal "above normal" highest "time critical";
`io`: none "very low" low normal high; `mem`: none "very low" low medium "below normal" normal.

### 2.5 Examples

```ini
@version = 3
@entry   = 0.30
@keep    = 0.22
@streak  = 2

*pN01  = pcores - (0,1)
*pN56  = pcores - (5,6)

game.exe: prio=high; aff=all; every=1 \
        ; prime+={ n=1; cpus=pcores }                                 # main logic thread: exclusive physical core
        ; prime+={ n=1; cpus=pcores; on=render.dll, nvwgf2umx.dll }   # render thread: exclusive core
        ; prime+={ ratio=2; cpus=pcores; on=engine.dll }              # helper pool: 2 threads per core

browsers { chrome.exe, elevation_service.exe }:
    prio=none; aff=ecores; io=low; every=4
```

## 3. The pool model (prime)

One construct covers every prime scenario. No `mode`, no `role`, no SMT
knobs: the allocation unit is always the physical core, and `ratio` alone
carries the placement policy.

```rust
struct Pool {
    on:    Vec<ModulePrefix>,  // start-module filter (+ optional !prio); empty = any
    cpus:  Vec<PhysCore>,      // C physical cores
    ratio: f64,                // >= 1.0, default 1.0
    n:     Option<usize>,      // default: floor(C * ratio)
    span:  usize,              // logical cpus per tier-1 thread, default 1
    prio:  PrioPolicy,         // tier-1 only: boost1 (default) | none | explicit level
    hyst:  Option<Hysteresis>, // per-pool entry/keep/streak override
}
```

Pool config keys: `n`, `ratio`, `span`, `cpus`, `on`, `prio`, `entry`,
`keep`, `streak`. `cpus` is required; everything else has defaults. `span`
must be >= 1 (hard error otherwise); `span` larger than the pool's logical
cpu count warns and clamps to that count.

### 3.1 Placement semantics

Let `C = number of physical cores in cpus`, `k = floor(ratio)`,
`n = n.unwrap_or(floor(C * ratio))`.

Selection (unchanged from v2 engine, per pool):
candidates = live threads whose start module matches `on` (any if empty),
minus threads already placed by earlier pools; ranked by delta cycles;
top-n chosen with hysteresis (keep-pass then promote-pass).

Placement:

1. Tier 1 - `min(n, C * k)` threads, chosen with TIER-MEMBERSHIP DEBOUNCE:
   a tier-1 incumbent that is still selected keeps tier 1 regardless of this
   loop's rank; only a fully UNSELECTED incumbent frees its slot, which the
   top-ranked challenger (including a tier-2 floater) then takes. Selection
   hysteresis alone cannot stabilize the [C*floor(ratio) .. C*ratio]
   boundary because both boundary threads stay selected - without this rule,
   workers whose roles rotate (live: cs2 tier0.dll) swap pin+boost /
   float+restore every loop. Each tier-1 thread is pinned to `span` logical
   cpus chosen by the DEAL SEQUENCE of the pool: all cores' first SMT
   siblings in pool order, then all second siblings, and so on (HT off: just
   the cores in order). New assignments take the next `span` slots in ring
   order (modular), SKIPPING slots held by kept incumbents - a blind cursor
   can double-book a kept single slot while another sits idle after a rank
   change (found while fixing the debounce). Incumbents deal before
   challengers. A span-2 thread lands on two DIFFERENT physical
   cores whenever the ring allows - full-core capacity, not two hyperthreads
   of one core. Reference vectors (the design's original examples): HT off,
   pool 5-7, span=2 -> T1={5,6} T2={7,5} T3={6,7}; HT on, physical cores
   (5,6)(7,8)(9,10), span=2 -> T1={5,7} T2={9,6} T3={8,10}. span=1 is the
   single-slot case (one logical per thread, distinct physical cores filled
   first). Placements are STICKY: a still-selected tier-1 thread keeps its
   current slot set while those slots remain free - rank changes alone never
   cause repinning, and the keep-pass stays zero-syscall. Priority = pool
   `prio` policy; `!prio` on a matched module wins. Ledger accounting stays
   at physical-core granularity: any core contributing >= 1 slot to a pool's
   tier-1 placements is claimed by that pool for cross-pool exclusion; the
   slot-level deal inside the pool is the pool's own business. Rationale for
   round-robin/dealing over bin-packing: cores in one pool are same-cluster,
   same-class by construction (users split classes via pcores/ecores
   aliases), so balancing adds nothing.
2. Tier 2 - the remaining `n - C * k` threads (exists only when ratio has a
   fractional part): each pinned to the FULL pool (all logical cpus of all C
   cores; floats freely). Priority untouched (original retained), which is
   automatically "slightly lower" whenever tier 1 is boosted.
3. Demote (as v2): fallen out of selection -> clear cpuset, restore original
   priority. Exception found by E2E (scenario C): a tier-2 thread shares
   cores with BOOSTED tier-1 threads, so its measured delta collapses below
   keep_min even though it is runnable - the keep-pass would eject and
   re-promote it every loop (oscillation). Ruling: a tier-2-placed thread
   whose scheduler state is runnable (Ready/Running/Standby/DeferredReady)
   is exempt from the keep threshold; it is starved BY its placement, not
   idle. Regression: select.rs tests starved_tier2_thread_survives_keep_pass
   and idle_placed_thread_still_drops.

Consequences:

- `ratio = 1.0` (default): k=1, n=C, tier 2 empty -> exactly one thread per
  core. `n=1` = exclusive single thread (main/render use case).
- Integer ratio = k: exactly k threads per core, round-robin.
- Fractional ratio: hard tier at k per core + overflow floaters at original
  priority.
- Worked example: cores=2, ratio=2.7 -> k=2, n=floor(5.4)=5. Top 4 threads
  round-robin 2-per-core on both cores; the 5th floats on both cores at
  original priority.
- Rationale for accepting any ratio >= 1: the ~2-threads-per-tick-queue
  observation is guidance for today's scheduler, not a law; do not clamp.

### 3.2 Pool interaction rules

1. Pools pick in declaration order. A thread placed by an earlier pool is
   invisible to later pools (same process).
2. A global core ledger records core -> owning pool across ALL processes.
   A pool claims only its tier-1 PLACEMENT FOOTPRINT (cores needed for the
   threads it will actually pin: min(n, C*k) worth, lowest-first), never its
   whole declared cpu set - E2E scenario E showed whole-set reservation
   starves later pools that legitimately share the set. Regression:
   select.rs test tier1_cores_needed_is_the_placement_footprint.
   Cores taken by a pool are removed from later pools' eligible sets, so
   ordered carve-out is the intended pattern: earlier exclusive pools (n=1)
   take their cores first, later pools spread over what remains (see the
   game.exe example in 2.5). Overlapping pool cpu sets are therefore legal
   and common; the load-time warning is scoped to two pools in one rule
   having IDENTICAL resolved cpu sets (the likely copy-paste accident).
   A pool that finds no free cores does nothing and logs why.
   Runtime starvation ruling: if the ledger leaves fewer free cores than the
   pool declared, tier-1 capacity shrinks to (free cores * k); selected
   threads beyond that capacity overflow to the SAME float treatment as
   tier 2 (full remaining pool, original priority). One uniform overflow
   rule covers both fractional-ratio tier 2 and ledger starvation.
3. Why `n=` survives as an optional key although ratio could size everything:
   ratio >= 1 cannot express "fewer threads than cores" (the n=1 exclusive
   main-thread case on an 8-core pool).

### 3.3 Migration note (honest delta)

v2's "all selected threads float on the whole set" has no exact v3
equivalent; closest is `ratio=1` (1:1, better isolation) or a fractional
ratio (mostly pinned + few floaters). The v2->v3 migrator maps v2 prime to
`ratio=1` and emits a comment noting the semantic delta.

## 4. Ideal processor rules (ideal+=)

Port of the v2 ideal feature: hint-based (`SetThreadIdealProcessorEx`), one
cpu hint per selected thread, restore previous ideal on demotion, same
hysteresis selector as pools. Keys: `cpus` (required), `on`, `entry`,
`keep`, `streak`. Must be processor-group aware end to end (fixes v2 bug 4).

## 5. Topology

Detected at startup via `GetLogicalProcessorInformationEx`
(RelationProcessorCore: SMT sibling sets + EfficiencyClass; groups), joined
onto the flat logical index space that the existing cpu-set code already
uses (GetSystemCpuSetInformation enumeration order), so built-in literal
values are directly usable in v3 cpu specs.

- Physical core = one relation; its logical indices = siblings (1 without
  SMT, 2 with).
- Efficiency classes: highest class present = P-cores; everything below =
  E-cores. Homogeneous machine: all cores P, `ecores` empty.
- Fallback if the API fails: each logical cpu is its own core, class P.
- Flat index for a (group, number) pair = its position in the existing
  GetSystemCpuSetInformation enumeration (matches v2 alias conventions).

`-topology` CLI mode prints: logical cpu count, group count, per-core table
(core id, sibling logical indices, efficiency class, P/E label), and the
evaluated `pcores` / `ecores` / `all` values in v3 cpu-spec syntax so users
can paste them into configs.

## 6. v2 -> v3 migration mapping (`-migrate` mode)

- `@MIN_ACTIVE_STREAK` -> `@streak`, `@KEEP_THRESHOLD` -> `@keep`,
  `@ENTRY_THRESHOLD` -> `@entry`.
- Aliases carry over; v2 `;` list separators become v3 `,` and lists inside
  algebra get parentheses.
- Positional fields -> keys: priority->prio, job_affinity->job,
  affinity->aff, cpuset->set (leading `@` -> `reset_ideal=true`),
  io->io, mem->mem, grade->every.
- Prime field: plain spec -> `prime+={ cpus=... }` (ratio=1 default;
  semantic-delta comment per 3.3). Segmented spec `*567@a.exe!normal;b.dll!above`
  -> ONE POOL PER SEGMENT, in original order, each with its own cpus and on=
  (this preserves the per-module cpu-subset mapping, which a single merged
  pool would lose to round-robin over the union). Ledger + declaration order
  resolve cores shared between segments.
- `?N` prefix -> `track=N`; `??N` -> `track=N` with no pool.
- Ideal field: each `*alias@mods` segment -> one `ideal+={ cpus=...; on=... }`.
- Groups: member lists converted from `:` to `,` separation.

## 7. Implementation steps

Status: steps 1-5 IMPLEMENTED (78 lib tests pass, zero new clippy warnings,
E2E-verified on a live hybrid machine: pool scenarios A-F plus ideal hints).
That covers the ideal+= port (step 5's core); what remains of step 5 is
hardening, per-symbol docs regen, and moving the v2 parser behind -legacy.
Additive throughout: the v2 parser and engine keep working untouched.

1. `src/topology.rs` + `-topology` CLI mode.
2. `src/config3/` - `cpu_expr.rs` + `mod.rs`: full v3 parser producing typed
   config (process fields, pools, ideal rules, hysteresis defaults), strict
   errors with line numbers; `-validate` handles v3 files (auto-detected via
   `@version = 3`). Unit tests for parser and cpu_expr (no Windows handles).
3. `src/config3/migrate.rs` + `-migrate` CLI mode (v2 file -> v3 file).
4. Pool engine (src/engine3/): decide/do split. Pure, handle-free,
   unit-tested decision core: per-pid cycle deltas, per-pool hysteresis
   selection (global @entry/@keep/@streak + per-pool overrides), two-tier
   round-robin placement incl. the uniform overflow rule, demote diff.
   Actuators execute decisions (SetThreadSelectedCpuSets /
   GetThreadPriority / SetThreadPriority / restore on demote), skipping
   syscalls when placement is unchanged (keep-pass = zero syscalls).
   Global CoreLedger: phys core -> owning (pid, pool); rebuilt on config
   reload. Integration: when the config file is v3, main.rs builds a
   Runtime3 - v3 process-level fields are translated into the existing
   ConfigResult/grade machinery (same actuators, same every=N semantics),
   while thread-level dispatch goes to engine3 pools INSTEAD of the v2
   prime/ideal path. ETW wake, hot reload (full engine3 state reset on
   reload), -dryrun (print decisions, no syscalls), and track=N exit
   reports all work for v3 rules. ideal+= is parsed but NOT applied in
   this step: load emits one "ideal+= not yet applied (step 5)" warning
   per rule carrying one. Fixes v2 bugs 1 and 2 by construction (streaks
   and candidate tracking are scoped per pid in engine3).
5. `ideal+=` port, group-aware; hardening; docs regen; v2 parser behind
   `-legacy`, then removal.

## 8. Conventions for implementation

- Rust edition 2024. No new external dependencies (hand-rolled parser).
- Comments and docs ASCII only. Comments explain WHY (design rationale,
  invariants, tradeoffs), not what the code restates.
- Follow existing style: `collections.rs` aliases (HashMap/HashSet/List),
  smallvec for bounded hot-path vectors, `log_message`/`log!` for output.
- Run `cargo fmt`, `cargo build`, `cargo test`, `cargo clippy` before done.
- Never commit; never push.
