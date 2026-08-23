# Args struct (bin/pg_worker.rs)

Parsed command-line arguments for a `pg_worker` run.

## Members

| Member | Type | Purpose |
|--------|------|---------|
| `duties` | `Vec<u32>` | One duty percentage (0-100) per worker thread, expanded from the `-spec` count x duty% items. |
| `flip` | `Option<u64>` | Seconds after which duty assignments rotate by half the thread count. `None` = no flip. |
| `run` | `Option<u64>` | Total runtime seconds; `None` = run forever. |
| `report_ms` | `u64` | Self-report interval in milliseconds (default 2000, clamped to a 50 ms minimum). |

## Remarks

`duties` is built by expanding each `-spec` item of the form `<count>x<duty%>` into `count` consecutive entries. For example, `2x100,2x50,2x10` produces six entries `[100, 100, 50, 50, 10, 10]`, and `main` spawns exactly one worker per entry. The length of this vector is therefore the "thread count" that drives the `-flip` rotation (`n / 2`) and the affinity/spec prints.

`flip` and `run` live here so the higher-level loop in [`main`](main.md) can compute wall-clock deadlines once (`Instant now + sec`) instead of re-parsing strings or re-deriving offsets on every report tick.

`report_ms` is the cadence of the reporter's self-report lines. It defaults to 2000 ms (matching the governor's 1 s polling interval at a readable factor) and is clamped to a 50 ms floor so a typo like `-report 1` cannot spam the log at millisecond rate and flood the e2e harness.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Produced by** | [`parse_args`](parse_args.md) |
| **Consumed by** | [`main`](main.md) |

## See Also

| Topic | Link |
|-------|------|
| Argument parser | [parse_args](parse_args.md) |
| Entry point | [main](main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
