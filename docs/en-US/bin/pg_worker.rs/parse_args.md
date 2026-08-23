# parse_args function (bin/pg_worker.rs)

Parses the process command line into an [`Args`](Args.md) struct.

## Syntax

```rust
fn parse_args() -> Args
```

## Return value

`Args` - the validated duty list plus optional flip/run deadlines and the report interval.

## Remarks

The function walks `std::env::args()` in a single forward pass, so flags may appear in any order. Recognized flags:

- **`-spec <threads>`** - one or more comma-separated `<count>x<duty%>` items, e.g. `2x100,2x50,2x10`. Each item expands into `count` duty entries. This is the only required flag.
- **`-flip <sec>`** - after N seconds, rotate duty assignments by half the thread count.
- **`-run <sec>`** - total runtime in seconds; omission runs forever.
- **`-report <ms>`** - self-report interval (default 2000, clamped to a 50 ms floor).

Unknown flags are silently ignored, which keeps the tool forgiving during manual harness runs.

Validation is strict *where it matters* and exits with code 2 on failure rather than degrading to a no-op, because a silent mis-spec would let an e2e run produce a plausible but wrong load profile:

- A `-spec` item missing the `x` separator, or with a non-numeric count/duty, prints `bad -spec item '<part>' (want <count>x<duty%>)` and exits 2.
- A duty above 100 prints `bad -spec item '<part>' (duty must be 0-100)` and exits 2.
- An empty duty list (no `-spec`, or only blank items) prints usage and exits 2.

The exit-code-2 convention matters to the harness: it distinguishes "user config error" from a normal `-run`-bounded exit, so a broken invocation fails fast in CI instead of silently burning no load.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Called by** | [`main`](main.md) |
| **Produces** | [`Args`](Args.md) |

## See Also

| Topic | Link |
|-------|------|
| Parsed result | [Args](Args.md) |
| Entry point | [main](main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
