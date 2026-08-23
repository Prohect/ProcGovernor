# ts function (bin/pg_worker.rs)

Formats the current wall clock time as a millisecond-precision local timestamp.

## Syntax

```rust
fn ts() -> String
```

## Return value

`String` - the current local time formatted as `HH:MM:SS.mmm`.

## Remarks

Every `pg_worker` log line starts with this timestamp, so the reporter's self-reports carry a millisecond-precision ordering key. This is what makes the cross-check possible: the e2e harness can align the governor's log lines ("this is what I set") with `pg_worker`'s lines ("this is what the OS actually has me at") in time, confirming the decide -> actuate pipeline on live threads.

It uses `chrono::Local` rather than `SystemTime` because the diagnostic is human-readable and the harness is run interactively in a user's locale; `chrono::Local` renders in the same timezone the operator is watching. Millisecond precision matters because the governor applies changes on a 1 s polling interval and flips at `-flip` boundaries, so correlating an observation to within a few milliseconds is enough to attribute it to the right action.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Used by** | [`main`](main.md) |

## See Also

| Topic | Link |
|-------|------|
| Entry point | [main](main.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
