# WINDOW constant (bin/pg_worker.rs)

The fixed duty-window length of every worker thread in `pg_worker`.

## Syntax

```rust
const WINDOW: Duration = Duration::from_millis(10);
```

## Remarks

`WINDOW` is deliberately a constant, not a CLI knob: the governor-facing reasoning in the module header is calibrated around it, and exposing it as a flag would let a test drift into a load profile the pricing in `DESIGN_V3.md` section 3 never assumed.

The value is 10 ms for two competing reasons:

- **Long enough** that delta-cycle ratios between duty levels are unambiguous. The governor polls at a 1 s interval, so a 10 ms duty window yields many complete windows per poll; a 50%-duty thread shows a stable ~50% cycle ratio rather than a single jittery sample.
- **Short enough** that a 100%-duty thread reads as "always on". A very long window would blur the boundary between a heavily-loaded and a never-idle thread.

The load model is: each worker spins for `duty%` of `WINDOW` and sleeps the remaining `(100 - duty)%`. To keep the short sleeps honest, `main` raises the system timer resolution to 0.5 ms at startup; otherwise a sub-15.6 ms sleep rounds up to the default 15.6 ms timer tick and inflates the effective duty ratio (e.g. a 50%-duty thread would actually run ~40% hot), which muddies the entry/keep threshold math in the governor.

## Requirements

| | |
|---|---|
| **Module** | `src/bin/pg_worker.rs` |
| **Used by** | [`worker_main`](worker_main.md) |

## See Also

| Topic | Link |
|-------|------|
| Worker loop | [worker_main](worker_main.md) |
| Busy-wait helper | [burn](burn.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
