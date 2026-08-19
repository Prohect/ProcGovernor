# ProcGovernor

<!-- languages -->
- 🇺🇸 [English](README.md)
- 🇨🇳 [中文 (简体)](README.zh-CN.md)

![GitHub Downloads (all assets, all releases)](https://img.shields.io/github/downloads/Prohect/ProcGovernor/total)


A high-performance Windows process management service written in Rust that automatically applies CPU affinity, priority, I/O priority, memory priority, and kernel-enforced job object affinity rules to running processes based on configuration files.

> **⚠️ v3 config format**: rules are now keyed (`name: prio=high; aff=pcores; ...`) with thread **pools** (`prime+={ ... }`) and topology-aware cpu expressions. A file opts in with `@version = 3` on its first non-comment line; legacy v2 positional configs still parse unchanged. Migrate with `ProcGovernor.exe -migrate -in old.ini -out new.ini`. Full design and rationale: [DESIGN_V3.md](DESIGN_V3.md).

## Overview

ProcGovernor continuously monitors running processes and applies customized scheduling policies based on rules defined in configuration files. It supports:

- **Process Priority Management**: Set process priority class (Idle to Real-time) — see [Priority Levels](#priority-levels)
- **Job Object Affinity**: Kernel-enforced CPU affinity via Windows Job Objects (prevents processes and children from running on excluded CPUs) — see [Job Object Affinity Limits](#job-object-affinity-limits)
- **CPU Affinity**: Hard-pin processes to specific logical processors (legacy ≤64 core systems) — see [`apply_affinity()`](docs/en-US/apply.rs/apply_affinity.md)
- **CPU Sets**: Soft CPU preferences across all processor groups (modern >64 core systems) — see [`apply_process_default_cpuset()`](docs/en-US/apply.rs/apply_process_default_cpuset.md)
- **Prime Thread Pools**: Dynamically identify CPU-intensive threads and pin them to physical cores with per-pool ratios — see [Prime Thread Pools](#prime-thread-pools) section below
- **Ideal Processor Assignment**: Soft thread-to-CPU hints for top N busiest threads — see [Ideal Processor Assignment](#ideal-processor-assignment) section below
- **I/O Priority Control**: Control disk I/O scheduling priority — see [`apply_io_priority()`](docs/en-US/apply.rs/apply_io_priority.md)
- **Memory Priority Control**: Adjust memory page priority for process working set — see [`apply_memory_priority()`](docs/en-US/apply.rs/apply_memory_priority.md)
- **Hot Reload**: Automatically detect and apply config file changes
- **Rule Frequency**: Control application frequency per process rule — see [Rule Frequency](#rule-frequency-every)

## Documentation

| Topic | Documentation |
|-------|---------------|
| **v3 Design** | [DESIGN_V3.md](DESIGN_V3.md) - Config format spec, pool model, topology, migration mapping |
| **Architecture** | [docs/main.md](docs/en-US/main.rs/README.md) - Main loop and entry point |
| **Configuration** | [docs/config.md](docs/en-US/config.rs/README.md) - Config parsing and CPU specifications |
| **Apply Logic** | [docs/apply.md](docs/en-US/apply.rs/README.md) - How settings are applied to processes |
| **Scheduler** | [docs/scheduler.md](docs/en-US/scheduler.rs/README.md) - Prime thread scheduler implementation |
| **CLI Options** | [docs/cli.md](docs/en-US/cli.rs/README.md) - Command-line arguments |
| **Priority Levels** | [docs/priority.md](docs/en-US/priority.rs/README.md) - Priority enum definitions |
| **Windows API** | [docs/winapi.md](docs/en-US/winapi.rs/README.md) - Windows API wrappers |
| **Logging** | [docs/logging.md](docs/en-US/logging.rs/README.md) - Error tracking and logging |
| **ETW Monitoring** | [docs/event_trace.md](docs/en-US/event_trace.rs/README.md) - ETW-based reactive process monitoring |

## Quick Start

1. Build or download the release binary
2. Download `config.ini` and `blacklist.ini` to your working directory
3. Edit `config.ini` to match your CPU topology (see [Configuration](#configuration) section)
4. Run with appropriate privileges:

```bash
# Basic usage with console output
ProcGovernor.exe -config my_config.ini -console

# Run with admin elevation (recommended for full functionality)
powershell -Command "Start-Process -FilePath './ProcGovernor.exe' -Verb RunAs -Wait"

# Show all available options
ProcGovernor.exe -helpall
```

## Features

| Feature | Description |
|---------|-------------|
| **Process Priority** | Set priority class: Idle, BelowNormal, Normal, AboveNormal, High, Realtime |
| **Job Object Affinity** | Kernel-enforced CPU affinity via Windows Job Objects (prevents child inheritance bypass). See [`apply_job_object_affinity()`](docs/en-US/apply.rs/apply_job_object_affinity.md) |
| **CPU Affinity** | Legacy mask-based affinity (≤64 cores, [`SetProcessAffinityMask`](docs/en-US/apply.rs/apply_affinity.md)) |
| **CPU Sets** | Modern soft CPU preferences (unlimited cores, [`SetProcessDefaultCpuSets`](docs/en-US/apply.rs/apply_process_default_cpuset.md)) |
| **Topology Detection** | Physical cores, SMT siblings and P/E classes detected at startup, powering the `pcores`/`ecores`/`all` cpu-expression built-ins (see `-topology`) |
| **Prime Thread Pools** | Repeatable `prime+=` pools pin the hottest threads to physical cores: `ratio=1` gives each selected thread its own core, fractional ratios add float-overflow threads at original priority; hysteresis selection with per-pool overrides; a global core ledger prevents cross-pool and cross-process collisions |
| **Ideal Processor Assignment** | Same selection as pools, but a soft `SetThreadIdealProcessorEx` hint instead of a hard pin (v3 parses and validates `ideal+=`; actuation lands in step 5 — see [Ideal Processor Assignment](#ideal-processor-assignment)) |
| **I/O Priority** | VeryLow, Low, Normal, High (requires admin for High) |
| **Memory Priority** | VeryLow, Low, Medium, BelowNormal, Normal |
| **Timer Resolution** | Configure system timer resolution for tighter loops |
| **Hot Reload** | Auto-reload config when files change |
| **ETW Process Monitoring** | Real-time process start/stop detection via Event Tracing for Windows |
| **Rule Grades** | Control how often each rule is applied |

see also: [Timer Resolution Bench](https://github.com/valleyofdoom/TimerResolution)

### Prime Thread Pools

Each `prime+={ ... }` in a rule declares one **pool**. Pools are the only prime construct: a pool selects its hottest matching threads every loop and pins them to physical cores from its `cpus` set:

```ini
game.exe: prio=high; aff=all; every=1 \
        ; prime+={ n=1; cpus=pcores }                                 # main logic thread: exclusive physical core
        ; prime+={ n=1; cpus=pcores; on=render.dll, nvwgf2umx.dll }   # render thread: exclusive core
        ; prime+={ ratio=2; cpus=pcores; on=engine.dll }              # helper pool: 2 threads per core
```

**How a pool works:**
- **Selection** (per pool, per loop): candidate threads are filtered by `on=` start-module prefixes, ranked by delta CPU cycles, and the top `n` are chosen with hysteresis — a placed thread keeps its slot above `keep`, a new thread must exceed `entry` for `streak` consecutive loops (defaults from `@entry`/`@keep`/`@streak`, overridable per pool)
- **Placement**: let `C` = physical cores in `cpus`, `k = floor(ratio)`, `n` defaults to `floor(C * ratio)`. The top `min(n, C*k)` threads pin **one thread per physical core** (round-robin; a still-valid placement costs zero syscalls). Any remaining selected threads (fractional `ratio` overflow) float on the whole pool at **original priority**
- **`span` (default 1)**: logical cpus each tier-1 thread takes, dealt from the pool's ring (every core's smt0 first, so multi-slot threads land on DIFFERENT physical cores when possible). Example: pool `5-7` with `span=2` deals T1=`5;6`, T2=`7;5`, T3=`6;7`
- **`ratio=1` (default)**: exactly one thread per core. **`n=1`**: an exclusive core for the single hottest thread
- **Priorities**: tier-1 threads get the pool's `prio` policy (`boost1` by default; `!prio` per module wins); float threads keep their original priority
- **Declaration order matters**: earlier pools pick threads and claim cores first. A global ledger records core ownership across **all** processes, so overlapping pool sets carve out instead of colliding (identical sets within one rule still trigger a load warning)
- **Demotion**: threads that fall out of selection get their cpu set cleared and original priority restored

See [DESIGN_V3.md](DESIGN_V3.md) section 3 for the full model including the starvation/overflow rulings.

**Thread Tracking Output:**
When a tracked process exits, detailed statistics are logged for top N threads:
- Thread ID and total CPU cycles consumed
- Start address resolved to `module.dll+offset` format
- Kernel time and user time
- Thread priority, base priority, context switches
- Thread state and wait reason

### Ideal Processor Assignment

An `ideal+={ ... }` rule assigns preferred processors to the most CPU-active threads, using the **same hysteresis-based selection** as pools, but as a soft `SetThreadIdealProcessorEx` hint instead of a hard cpu-set pin: top thread per listed cpu, previous ideal restored on demotion, zero-syscall keep-pass.

```ini
cs2.exe: ... ; ideal+={ cpus=*5; on=cs2.exe } ; ideal+={ cpus=*6; on=nvwgf2umx.dll }
```

> **Current state (step 5 pending):** v3 parses and validates `ideal+=` (so configs are forward-ready and `-migrate` output is complete), but actuation is not wired yet — rules carrying `ideal+=` log one warning at load and the hints are not applied until step 5 lands. The v2 engine's ideal implementation is unaffected and remains available to legacy v2 configs.

### Ideal Processor Reset

When a process's CPU affinity is changed, ProcGovernor automatically resets per-thread ideal processor assignments to prevent Windows from clamping threads to narrow CPU ranges.

This can also be enabled for CPU set changes with `reset_ideal=true`:

```ini
# After setting CPU set to ecores, redistribute thread ideal processors across them
game.exe: prio=normal; aff=all; set=ecores; reset_ideal=true
```

**How it works:**
- Collects threads' total CPU time and sorts in descending order
- Assigns ideal processors round-robin across the configured CPUs
- Applies a small random shift to avoid clumping
- Runs automatically after affinity changes, or after CPU set changes when `@` prefix is used

See [`reset_thread_ideal_processors()`](docs/en-US/apply.rs/reset_thread_ideal_processors.md) for implementation details.

## Configuration

A v3 config file opens with `@version = 3`, then mixes four statement kinds, one per line:

```ini
@version = 3
@entry = 0.30                          # hysteresis defaults: @entry/@keep/@streak
*pN01 = pcores - (0,1)                 # alias = cpu expression

game.exe: prio=high; aff=all; every=1 \        # rule: name: k=v; k=v ...
        ; prime+={ n=1; cpus=pcores }          #   pools/ideals are repeatable
browsers { chrome.exe, firefox.exe }: aff=ecores; io=low; every=4   # group
```

Fields are keyed and order-free; omitting a key means "don't touch". Long rules wrap by starting the next line with `;`. Parsing is strict: unknown keys, unknown aliases, and dangling tokens are hard errors with line numbers (`-validate`).

> **Migrating from v2**: run `ProcGovernor.exe -migrate -in old.ini -out new.ini`. The v2 positional format (`name:priority:job_affinity:affinity:...`) still parses when the file has no `@version` line.

### Job Object Affinity Limits

The `job` key applies a **kernel-enforced** CPU affinity via Windows Job Objects. Unlike regular `affinity` (which is inherited by child processes but can be overridden — a child can call `SetProcessAffinityMask` on itself to escape the parent's restriction), job object affinity limits are enforced by the kernel and cannot be bypassed by the process or any of its children (escaping would require job object API access with proper token and privileges).

**Key differences from regular affinity:**

| Property | `job` (Job Object) | `aff` (SetProcessAffinityMask) |
|----------|-----------------------------|--------------------------------------|
| Enforcement | Kernel-level | Process-level |
| Child inheritance | Children inherit the limit AND cannot change it | Children inherit but can override via `SetProcessAffinityMask` |
| Can be bypassed | No (kernel rejects `SetProcessAffinityMask`; escape requires job object API + privileges) | Yes (child can call `SetProcessAffinityMask` on itself) |
| Persists after exit | Yes (job object is named) | No |

**Usage:** Set `job` to restrict processes to specific CPUs, then use `aff` for a potentially tighter subset. Omit `job` to skip (no job object).

```ini
# Job object enforces E-cores only; process affinity also set to E-cores:
chrome.exe: prio=normal; job=ecores; aff=ecores; io=low

# Job object enforces P-cores; process sees all CPUs (soft affinity unrestricted):
game.exe: prio=high; job=pcores; aff=all

# No job object (legacy behavior):
notepad.exe: prio=normal; aff=pcores
```

See [`apply_job_object_affinity()`](docs/en-US/apply.rs/apply_job_object_affinity.md) and [`JobObjectManager`](docs/en-US/job_object.rs/JobObjectManager.md) for implementation details.

### CPU Expressions

Anywhere a cpu set is expected (`job`, `aff`, `set`, pool/ideal `cpus`), the value is a cpu expression:

| Form | Example | Description |
|------|---------|-------------|
| Built-in | `pcores`, `ecores`, `all` | Logical indices by detected topology (P = highest efficiency class). HT-proof: values follow the actual machine (`-topology` prints them) |
| Range | `0-7` | Cores 0 through 7 |
| Single | `5` | Single core (NOT a bitmask) |
| List | `(0,2,4-6)` | Parenthesized list of singles/ranges |
| Hex mask | `0xFF` | Legacy format (≤64 cores only) |
| Alias | `*pN01` | Reference to a `*name = ...` definition |
| Algebra | `pcores - (0,1)`, `all - (5,6,7) + ecores` | `+` union, `-` subtraction (lists need parens here) |

**Important:** Plain numbers mean core indices, not bitmasks. Indices beyond the machine's logical cpu count are hard errors, so typos cannot silently no-op.

### Rule Frequency (`every`)

The `every` key (default: 1) controls how often a rule is applied:

| Value | Frequency | Use Case |
|-------|-----------|----------|
| `1` | Every loop | Critical processes (games, real-time apps) |
| `2` | Every 2nd loop | Semi-critical processes |
| `5` | Every 5th loop | Background utilities |
| `10` | Every 10th loop | Rarely changing processes |

### Priority Levels

**Process Priority:** `none`, `idle`, `below normal`, `normal`, `above normal`, `high`, `real time`

**Thread Priority:** `none`, `idle`, `lowest`, `below normal`, `normal`, `above normal`, `highest`, `time critical`

**I/O Priority:** `none`, `very low`, `low`, `normal`, `high` (admin required for high)

**Memory Priority:** `none`, `very low`, `low`, `medium`, `below normal`, `normal`

For the complete format reference see the header of [config/config.ini](config/config.ini) (also printed by `-helpall`) and [DESIGN_V3.md](DESIGN_V3.md).

## Command Line Options

### Basic Options

| Option | Description | Default |
|--------|-------------|---------|
| `-help` | Show basic help | - |
| `-helpall` | Show detailed help with examples | - |
| `-console` | Output to console instead of log files | Log to file |
| `-config <file>` | Custom config file | `config.ini` |
| `-blacklist <file>` | Blacklist file for `-find` mode | - |
| `-noUAC` | Run without requesting admin privileges | Request elevation |
| `-interval <ms>` | Check interval in milliseconds (min: 16) | `5000` |
| `-resolution <ticks>` | Timer resolution (1 tick = 0.0001ms), `0` = don't set | - |

### Operating Modes

| Mode | Description |
|------|-------------|
| `-convert` | Convert Process Lasso config (`-in <file> -out <file>`) — emits **v2** format; run `-migrate` on the result |
| `-migrate` | Migrate a v2 config file to v3 syntax (`-in <file> -out <file>`) |
| `-autogroup` | Auto-group rules with identical settings into named groups (`-in <file> -out <file>`) — **v2 files only** |
| `-topology` | Print detected CPU topology (per-core table, P/E labels) and evaluated `pcores`/`ecores`/`all` built-ins |
| `-find` | Log unmanaged processes with default affinity |
| `-validate` | Validate config file syntax without running |
| `-processlogs` | Process logs to find new processes and search paths |
| `-dryrun` | Show what would be changed without applying |

### Debug Options

| Option | Description |
|--------|-------------|
| `-loop <count>` | Number of loops to run (default: infinite) |
| `-logloop` | Log message at start of each loop |
| `-noDebugPriv` | Don't request SeDebugPrivilege |
| `-noIncBasePriority` | Don't request SeIncreaseBasePriorityPrivilege |
| `-noETW` | Don't start ETW process monitoring |
| `continuous_process_level_apply` | Re-apply process-level settings every loop instead of once per PID |

See [cli.md](docs/en-US/cli.rs/README.md) for complete CLI documentation.

## Tools

### Config Validation

Validate your configuration before running:
```bash
ProcGovernor.exe -validate -config my_config.ini
```

### Dry Run Mode

Preview changes without applying them:
```bash
ProcGovernor.exe -dryrun -noUAC -config test.ini
```

### Process Discovery

Find processes not covered by your config:
```bash
ProcGovernor.exe -find -blacklist blacklist.ini
```

### Config Conversion

Convert Process Lasso config format (emits **v2** syntax; follow up with `-migrate` for v3):
```bash
ProcGovernor.exe -convert -in prolasso.ini -out my_config_v2.ini
ProcGovernor.exe -migrate -in my_config_v2.ini -out my_config.ini
```

### Config Migration

Migrate a v2 config to v3 syntax (rules, groups, aliases, constants and comments preserved; one `prime+=` pool per v2 prime segment; `@` cpuset flag becomes `reset_ideal=true`; `?N`/`??N` become `track=N`):
```bash
ProcGovernor.exe -migrate -in config_v2.ini -out config.ini
```

Note the intentional semantic delta: v2 prime floated all selected threads on the whole cpu set, while the migrated `prime+=` pools default to `ratio=1` (one thread per physical core) — usually better isolation, but review your pools.

### Config Auto-Grouping

> **v2 files only**: the auto-grouper predates v3 and parses the positional format. For v3 configs, group by hand — members are comma/newline separated and each may keep its own comment line.

Automatically merge rules with identical settings into named group blocks:
```bash
ProcGovernor.exe -autogroup -in config_v2.ini -out config_grouped.ini
```

Rules that share the exact same rule string are collected into a `grp_N { }` block, with members sorted alphabetically. Groups that fit within 128 characters are written on a single line; larger groups wrap across multiple lines with `: `-separated members, each line kept under 128 characters.

**Input:**
```ini
explorer.exe:none:*a:*e:0:none:none:0:4
cmd.exe:none:*a:*e:0:none:none:0:4
notepad.exe:none:*a:*e:0:none:none:0:4
```

**Output:**
```ini
grp_0 { cmd.exe: explorer.exe: notepad.exe }:none:*a:*e:0:none:none:0:4
```

The preamble (`@constants`, `*aliases`, and leading comments) is preserved verbatim. Per-process inline comments between rules are dropped during regrouping.

See [`sort_and_group_config()`](docs/en-US/config.rs/sort_and_group_config.md) for implementation.

## Privileges and Capabilities

### What You Need to Know

| Target Process | No Admin | Admin | Notes |
|----------------|----------|-------|-------|
| Same-user processes | ✅ Full | ✅ Full | Works without elevation |
| Elevated processes | ❌ | ✅ Full | Needs admin |
| SYSTEM processes | ❌ | ✅ Full | Needs admin |
| Protected processes | ❌ | ❌ | Even admin cannot modify |

| Rule | No Admin | Admin | Notes |
|------|----------|-------|-------|
| Process Priority | ✅ | ✅ | All levels work |
| CPU Affinity | ✅ | ✅ | ≤64 cores only |
| CPU Sets | ✅ | ✅ | Works on >64 cores |
| Prime Scheduling | ✅ | ✅ | Thread-level CPU sets |
| I/O Priority - High | ❌ | ✅ | Requires admin (SeIncreaseBasePriorityPrivilege) |
| Memory Priority | ✅ | ✅ | All levels work |

**Recommendation:** Run with admin privileges for full functionality, especially for I/O priority `high` and managing SYSTEM processes.

## Building

### Requirements

- Rust toolchain (edition 2021 or 2024)
- Windows SDK
- Visual Studio Build Tools (for MSVC) or MinGW (for GNU toolchain)

### Build Commands

```bash
# Release build
cargo build --release

# Run tests
cargo test

# Validate config
cargo build --release && ./target/release/ProcGovernor.exe -validate
```

### Output

The release binary will be at:
```
target/release/ProcGovernor.exe
```

## How It Works

ProcGovernor continuously monitors running processes and applies configured rules for process priority, CPU affinity/sets, I/O/memory priority, prime thread pools, and ideal processor hints. Each loop takes a process snapshot, ranks threads by CPU cycles, and lets each pool decide placements (hysteresis selection + ratio-driven core assignment) before actuators execute the diff — a keep-pass costs zero syscalls. A global ledger prevents core collisions across pools and processes. It uses ETW for reactive process detection and supports hot reloading of config files.

For detailed architecture and implementation, see [docs/main.md](docs/en-US/main.rs/README.md).

## Known Behaviors

7. **`[SET_AFFINITY][ACCESS_DENIED]` on own child processes**: When this service spawns a child process (e.g. `conhost.exe` attached by a scheduled task runner or a UAC re-launch) that happens to match one of the configured rules, it will attempt to apply affinity and log a line such as:

   ```
   apply_config: [SET_AFFINITY][ACCESS_DENIED]  6976-conhost.exe
   ```

   to `.find.log`. This is **intentional** — the service applies rules to every matching process name it sees in the snapshot, including its own short-lived children. The child is terminated before the main loop starts (see startup cleanup), so this entry will appear at most once per run and can be safely ignored.

8. **`[OPEN][ACCESS_DENIED]` per-thread deduplication**: When [`apply_process_level()`](docs/en-US/main.rs/apply_process_level.md)/[`apply_thread_level()`](docs/en-US/main.rs/apply_thread_level.md) fails to open a process or thread due to `ACCESS_DENIED` (or any other error), the error is written to `.find.log` exactly once per unique `(pid, tid, process_name, operation)` combination. After each snapshot, the deduplication map is reconciled: entries whose PID has exited or been reused for a different executable are evicted, so if the same process name later re-appears under a new PID the error fires once more. Multiple concurrent instances of the same executable (e.g. several `svchost.exe` processes with different PIDs) are tracked independently — one denied instance never silences errors for any other PID sharing the same name.

See [`is_new_error()`](docs/en-US/logging.rs/is_new_error.md) for error deduplication implementation.

## Known Limitations

1. **CPU Affinity ≤64 cores**: The legacy `SetProcessAffinityMask` API only works within a single processor group. For >64 core systems, use CPU Sets instead.

2. **Job Object Affinity ≤64 cores**: The `JOB_OBJECT_LIMIT_AFFINITY` mask is a 64-bit value, limiting kernel-enforced job object affinity to a single processor group (≤64 logical processors). Jobs will not be created for CPU specs where all indices are ≥64.

3. **Multi-group/NUMA systems**: This project has not been tested on multi-processor-group or NUMA systems. v3 pools pin via cpu sets (group-aware by design), but the legacy `ideal` path and v2 engine still assume processor group 0; full group-awareness for `ideal+=` lands with its step-5 actuation. Systems with >64 logical processors or multiple CPU groups may experience unexpected behavior.

4. **Protected processes**: Processes like `csrss.exe` and `smss.exe` cannot be modified, even with admin privileges.

5. **Console output with elevation**: When using `-console` with UAC elevation, the elevated process spawns in a new window that closes immediately. Use log file output instead.

6. **Thread start address resolution**: Requires admin elevation with SeDebugPrivilege. Without elevation, start addresses show as `0x0`.

7. **Timer resolution**: The system timer resolution affects loop precision. Very low values (<1ms) may impact system stability.

## Contributions

Issues and pull requests are welcome.

Please update the commit SHA here when you try to update this README: **[29c0140](https://github.com/Prohect/ProcGovernor/tree/29c0140cfc5ad80a5ee53fea0ce61fedb90783aa)**. This give the developer a way to compare source code from the newest to understand changes.

## License

License [LICENSE](LICENSE).
