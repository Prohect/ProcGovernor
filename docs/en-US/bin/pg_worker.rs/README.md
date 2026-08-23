# pg_worker module (ProcGovernor)

`pg_worker` is a diagnostic worker binary that the service can spawn to generate CPU load on chosen thread sets and self-report the OS scheduler state a governor applied to it. External stress tools (CPUSTRES and similar) can create load, but they cannot *report* what the scheduler actually did - selected CPU sets, boosted thread priority, ideal processor, and per-thread cycle deltas. This binary closes that gap: each worker thread busy-burns a 10 ms duty window (spin for `duty%`, sleep the rest) and the process prints its selected CPU set ids, current ideal processor flat index, current CPU, thread priority, and cycle deltas. The end-to-end test then cross-checks the governor's log ("this is what I set") against this tool's self-report ("this is what the OS actually has me at"), proving the whole decide -> actuate pipeline on live threads.

The load model is calibrated around a fixed 10 ms `WINDOW`: long enough that delta-cycle ratios between duty levels are unambiguous at the governor's 1 s polling interval, short enough that a 100%-duty thread reads as "always on". The timer resolution is raised to 0.5 ms at startup so the short window sleeps do not round up to the 15.6 ms default and collapse the duty ratios.

## CLI

| Flag | Meaning |
|------|---------|
| `-spec <threads>` | Count x duty% item per thread, e.g. `2x100,2x50,2x10` |
| `-flip <sec>` | After N seconds, rotate duty assignments by half the thread count (hot threads go cold, cold go hot) |
| `-run <sec>` | Total runtime in seconds, then exit (omission = run forever) |
| `-report <ms>` | Self-report interval in milliseconds (default 2000) |

## Functions

| Name | Description |
|------|-------------|
| [parse_args](parse_args.md) | Parses `-spec`, `-flip`, `-run`, `-report` into an [Args](Args.md) struct; exits with code 2 on malformed input. |
| [ts](ts.md) | Formats the current local time as `HH:MM:SS.mmm` for log-line prefixes. |
| [burn](burn.md) | Busy-spins for a `Duration` through a `black_box`-fed LCG so the work is real retired cycles. |
| [worker_main](worker_main.md) | Worker loop: burns `duty%` of `WINDOW`, sleeps the remainder, samples the current CPU in its own execution site. |
| [selected_cpusets](selected_cpusets.md) | Reads one thread's selected CPU sets and returns them as flat logical indices. |
| [ideal_flat_index](ideal_flat_index.md) | Maps a thread's ideal `PROCESSOR_NUMBER` to the flat logical index space. |
| [main](main.md) | Entry point: parse args, raise timer resolution, spawn workers, and run the reporter loop. |

## Structs

| Name | Description |
|------|-------------|
| [Args](Args.md) | Parsed CLI arguments: duty list, flip/run timeouts, report interval. |
| [Slot](Slot.md) | Per-thread state shared with the reporter (atomic only, so the reporter never blocks a hot thread). |

## Constants

| Name | Description |
|------|-------------|
| [WINDOW](WINDOW.md) | Fixed 10 ms duty-window length, calibrated around the governor's polling interval. |

## See Also

| Topic | Link |
|-------|------|
| v3 pool engine | [engine3](../../engine3/) |
| CPU-set -> flat index mapping | [indices_from_cpusetids](../../winapi.rs/indices_from_cpusetids.md) |
| Ideal processor query | [get_thread_ideal_processor_ex](../../winapi.rs/get_thread_ideal_processor_ex.md) |
| CPU index formatting | [format_cpu_indices](../../config.rs/format_cpu_indices.md) |
| Thread priority enum | [ThreadPriority](../../priority.rs/ThreadPriority.md) |
| Apply engine | [apply.rs](../../apply.rs/README.md) |

*Documented for Commit: [fd0236b](https://github.com/Prohect/ProcGovernor/tree/fd0236b39c8f9dc82c59a0ffefc020e3f49030f0)*
