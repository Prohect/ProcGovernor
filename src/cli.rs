use crate::{get_use_console, log};
use windows::core::Result;

#[derive(Debug, Default)]
pub struct CliArgs {
    pub interval_ms: u32,
    pub help_mode: bool,
    pub help_all_mode: bool,
    pub convert_mode: bool,
    pub migrate_mode: bool,
    pub autogroup_mode: bool,
    pub find_mode: bool,
    pub validate_mode: bool,
    pub process_logs_mode: bool,
    pub topology_mode: bool,
    pub dry_run: bool,
    pub config_file_name: String,
    pub blacklist_file_name: Option<String>,
    pub in_file_name: Option<String>,
    pub out_file_name: Option<String>,
    pub no_uac: bool,
    pub loop_count: Option<u32>,
    pub time_resolution: u32,
    pub log_loop: bool,
    pub skip_log_before_elevation: bool,
    pub no_debug_priv: bool,
    pub no_inc_base_priority: bool,
    pub no_etw: bool,
    pub continuous_process_level_apply: bool,
}

impl CliArgs {
    pub fn new() -> Self {
        Self {
            interval_ms: 5000,
            config_file_name: "config.ini".to_string(),
            ..Default::default()
        }
    }
}

pub fn parse_args(args: &[String], cli: &mut CliArgs) -> Result<()> {
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-help" | "--help" | "-?" | "/?" | "?" => {
                cli.help_mode = true;
            }
            "-helpall" | "--helpall" => {
                cli.help_all_mode = true;
            }
            "-console" => {
                *get_use_console!() = true;
            }
            "-noUAC" | "-nouac" => {
                cli.no_uac = true;
            }
            "-convert" => {
                cli.convert_mode = true;
            }
            "-migrate" => {
                cli.migrate_mode = true;
            }
            "-autogroup" => {
                cli.autogroup_mode = true;
            }
            "-find" => {
                cli.find_mode = true;
            }
            "-validate" => {
                cli.validate_mode = true;
                *get_use_console!() = true;
            }
            "-processlogs" => {
                cli.process_logs_mode = true;
            }
            "-topology" => {
                cli.topology_mode = true;
                // pure info tool: console output is the whole point
                *get_use_console!() = true;
            }
            "-dryrun" | "-dry-run" | "--dry-run" => {
                cli.dry_run = true;
            }
            "-interval" if i + 1 < args.len() => {
                cli.interval_ms = args[i + 1].parse().unwrap_or(5000).clamp(16, 86400000);
                i += 1;
            }
            "-loop" if i + 1 < args.len() => {
                cli.loop_count = Some(args[i + 1].parse().unwrap_or(1).max(1));
                i += 1;
            }
            "-resolution" if i + 1 < args.len() => {
                cli.time_resolution = args[i + 1].parse().unwrap_or(0);
                i += 1;
            }
            "-logloop" => {
                cli.log_loop = true;
            }
            "-config" if i + 1 < args.len() => {
                cli.config_file_name = args[i + 1].clone();
                i += 1;
            }
            "-blacklist" if i + 1 < args.len() => {
                cli.blacklist_file_name = Some(args[i + 1].clone());
                i += 1;
            }
            "-in" if i + 1 < args.len() => {
                cli.in_file_name = Some(args[i + 1].clone());
                i += 1;
            }
            "-out" if i + 1 < args.len() => {
                cli.out_file_name = Some(args[i + 1].clone());
                i += 1;
            }

            "-skip_log_before_elevation" => {
                cli.skip_log_before_elevation = true;
            }
            "-noDebugPriv" | "-nodebugpriv" => {
                cli.no_debug_priv = true;
            }
            "-noIncBasePriority" | "-noincbasepriority" => {
                cli.no_inc_base_priority = true;
            }
            "-no_etw" | "-noetw" => {
                cli.no_etw = true;
            }
            "-continuous_process_level_apply" => {
                cli.continuous_process_level_apply = true;
            }
            _ => {}
        }
        i += 1;
    }
    Ok(())
}

pub fn print_help() {
    *get_use_console!() = true;
    log!(
        r#"
    A Windows service to manage process priority, CPU affinity, IO priority, and memory priority.
    usage: ProcGovernor.exe [args]

    Common Options:
      -help | --help       show this help message
      -helpall             detailed options and debugging features.
      -console             output to console instead of log file
      -config <file>       config file to use (default: config.ini)
      -find                find processes with default affinity (-blacklist <file>)
      -interval <ms>       check interval in milliseconds (default: 5000)

      -noUAC               disable UAC elevation request
      -resolution <t>      time resolution 5210 -> 0.5210ms (default: 0, 0 means do not set time resolution)

    Modes:
      -validate            validate config file syntax without running
      -topology            print CPU topology and v3 cpu-spec built-ins (pcores/ecores/all) and exit
      -processlogs         process logs (from -find mode) to find new processes and search paths (-config <file> -blacklist <file> -in <logs dir> -out <file>)
      -dryrun              show what would be changed without applying
      -convert             convert Process Lasso config (-in <file> -out <file>)
      -migrate             migrate a v2 config to v3 syntax (-in <file> -out <file>)
      -autogroup           auto-group rules with identical settings (-in <file> -out <file>)
    "#
    );
}

pub fn print_cli_help() {
    log!(
        r#"
        A Windows service to manage process priority, CPU affinity, IO priority, and memory priority.
        usage: ProcGovernor.exe [args]

        === COMMAND LINE OPTIONS ===

        Basic Arguments:
          -help | --help                    print basic help message
          -? | /? | ?                       print basic help message
          -helpall | --helpall              print this detailed help with debug options
          -console                          use console as output instead of log file
          -noUAC | -nouac                   disable UAC elevation request
          -config <file>                    the config file u wanna use (config.ini by default)
          -find                             find those whose affinity is same as system default which is all possible cores windows could use
          -blacklist <file>                 the blacklist for -find
          -interval <ms>                    set interval for checking again (5000 by default, minimal 16)
          -resolution <t>                   time resolution 5210 -> 0.5210ms (default: 0, 0 means do not set time resolution)

          Operating Modes:
          -validate                         validate config file for syntax errors and undefined aliases then exit
          -topology                         print detected CPU topology (per-core table, P/E labels) and evaluated v3 built-ins (pcores/ecores/all) then exit
          -processlogs                      process logs (from -find mode) to find new processes and search paths with everything (-config <file> -blacklist <file> -in <logs dir> -out <file>)
          -dryrun                           simulate changes without applying (shows what would happen)
          -convert                          convert process configs from -in <file>(from process lasso) to -out <file>
          -migrate                          migrate a v2 config file to v3 syntax (DESIGN_V3.md section 6) from -in <file> to -out <file>
          -autogroup                        auto-group rules with identical settings into named group blocks (-in <file> -out <file>)
          -in <file>                        input file for -convert / logs directory for -processlogs (default: logs)
          -out <file>                       output file for -convert / results file for -processlogs (default: new_processes_results.txt)

          Debug & Testing Options:
          -loop <count>                     number of loops to run (default: infinite) - for testing
          -logloop                          log a message at the start of each loop for testing
          -noDebugPriv                      not request SeDebugPrivilege
          -noIncBasePriority                not request SeIncreaseBasePriorityPrivilege
          -no_etw | -noetw                  not request ETW tracing
          -continuous_process_level_apply   process-level settings (priority, affinity, CPU set, IO priority, memory priority) are re-applied on every grade fit polling iteration instead of only once per PID.

        === DEBUGGING ===

        Quick debug command (non-admin):
          ProcGovernor.exe -console -noUAC -logloop -loop 3 -interval 2000 -config test.ini

        Admin debug (check log file after, do NOT use -console):
          ProcGovernor.exe -logloop -loop 3 -interval 2000 -config test.ini
          Then check: logs/YYYYMMDD.log

        Note: When running with UAC elevation, -console output goes to a new session
        that cant be shown in currerent session. Use log files instead.
        "#
    );
}

/// Returns the v3 configuration format help printed by -helpall.
///
/// Mirrors the header block of the shipped config/config.ini so the binary
/// and the shipped config never document two different formats. For design
/// rationale see DESIGN_V3.md; per-symbol docs: docs/en-US/cli.rs/README.md.
///
/// NOTE: -convert embeds get_v2_config_help_lines() instead, because the
/// Process Lasso converter still emits v2 positional rules.
pub fn get_config_help_lines() -> Vec<&'static str> {
    vec![
        r#"
        ## ============================================================================
        ## ProcGovernor Configuration File (v3 format)
        ## ============================================================================
        ##
        ## The first non-comment line MUST be '@version = 3' - it selects the parser.
        ## Full design + rationale: DESIGN_V3.md.
        ## Check your config: -validate     Print CPU topology: -topology
        ## Migrate a v2 config: -migrate -in old.ini -out new.ini
        ##
        ## ----------------------------------------------------------------------------
        ## STATEMENTS (one per line)
        ## ----------------------------------------------------------------------------
        ##   @name = value       directive: hysteresis defaults @entry/@keep/@streak
        ##                       (thread enters top-n at >= entry * max cycles, keeps
        ##                       its slot at >= keep * max, after 'streak' active
        ##                       loops; keep entry >= keep)
        ##   *name = cpu_expr    alias definition, referenced later as *name
        ##   name: k=v; k=v ...  rule for one process (order-free, all optional)
        ##   label { a.exe, b.exe }: k=v; ...   group (members comma/newline
        ##                       separated; label is documentation only)
        ##   Wrap long rules by starting the next line with ';' (or trailing '\')
        ##
        ## ----------------------------------------------------------------------------
        ## CPU EXPRESSIONS
        ## ----------------------------------------------------------------------------
        ##   all / pcores / ecores   built-ins from detected topology (HT-proof)
        ##   0-7    range            5   single index (NOT a bitmask)
        ##   (0,1,4-6)   list        0xFF   legacy hex mask (<=64 cpus)
        ##   expr + expr / expr - expr   union / subtract (lists need parens here)
        ##   Examples: pcores - (0,1)      all - (5,6,7) + ecores
        ##
        ## ----------------------------------------------------------------------------
        ## RULE KEYS
        ## ----------------------------------------------------------------------------
        ##   prio  = none|idle|below normal|normal|above normal|high|real time
        ##   job   = cpu_expr   kernel-enforced affinity (job object, child-proof)
        ##   aff   = cpu_expr   process affinity mask
        ##   set   = cpu_expr   process default cpu sets (soft preference)
        ##   reset_ideal = true redistribute thread ideal cpus after aff/set change
        ##   io    = none|very low|low|normal|high   (high needs admin)
        ##   mem   = none|very low|low|medium|below normal|normal
        ##           working-set page priority: lower = pages reclaimed first under
        ##           memory pressure ('very low' suits cache-like background apps)
        ##   every = N          apply this rule every Nth loop (default 1)
        ##   track = N          on process exit, log top-N threads by cycles
        ##
        ##   prime+={ ... }     a thread pool (repeatable; declaration order matters:
        ##                      earlier pools pick threads and cores first)
        ##     cpus = cpu_expr  physical cores this pool may use (required)
        ##     n    = N         threads to select (default floor(cores * ratio))
        ##     ratio = R >= 1   threads per core. Top cores*floor(R) selected threads
        ##                      pin 1-per-core round-robin; the fractional overflow
        ##                      floats on the whole pool at original priority.
        ##                      ratio=1 (default) = one thread per core;
        ##                      n=1 = exclusive core for the hottest thread.
        ##     span = S         logical cpus per tier-1 thread, dealt from the pool's
        ##                      ring (smt0 of every core first). Default 1; span=2
        ##                      gives two DIFFERENT cores when the ring allows, e.g.
        ##                      pool 5-7 span=2: T1=5;6 T2=7;5 T3=6;7
        ##     on   = mod.dll, other.dll!highest   start-module filter + optional
        ##                      per-module thread priority (empty = any module)
        ##     prio = boost1|none|<thread priority>  tier-1 priority (default boost1)
        ##     entry/keep/streak = per-pool hysteresis overrides
        ##
        ##   ideal+={ cpus=...; on=... }   ideal-cpu hints (top thread per cpu, same
        ##                      selection, soft hint instead of a hard pin)
        ##   Thread priorities: none|idle|lowest|below normal|normal|above normal|
        ##                      highest|time critical
        ##
        ## ----------------------------------------------------------------------------
        ## NOTES
        ## ----------------------------------------------------------------------------
        ## - Pool cpu sets may overlap intentionally: cores are claimed in
        ##   declaration order (global ledger); later pools get what remains.
        ## - v2's 'float all prime threads on the whole set' has no exact v3 form;
        ##   ratio=1 (1:1) is the close, usually better, replacement.
        ## - No HT on/off alias blocks anymore: pcores/ecores/all follow the machine.
        ## - Legacy v2 positional configs (no @version line) still parse; this
        ##   help documents the current format only. Migrate with -migrate.
        ## ============================================================================"#,
    ]
}

/// Returns the legacy v2 configuration format help.
///
/// Kept solely for convert(): the Process Lasso converter still emits v2
/// positional rules, so its output file must carry the matching v2 header.
/// Help modes never print this; v3 is documented by get_config_help_lines().
pub fn get_v2_config_help_lines() -> Vec<&'static str> {
    vec![
        r#"
        ## ============================================================================
        ## ProcGovernor Configuration File (v2 legacy format)
        ## ============================================================================
        ##
        ## This config file defines CPU affinity, priority, and scheduling rules for
        ## Windows processes. Customize the aliases below to match YOUR CPU topology.
        ## Migrate this file to the current v3 format with:
        ##   ProcGovernor.exe -migrate -in this_file.ini -out config_v3.ini
        ##
        ## ----------------------------------------------------------------------------
        ## CONFIG FORMAT
        ## ----------------------------------------------------------------------------
        ##   process_name:priority:job_affinity:affinity:cpuset:prime_cpus[@startModuleName1;startModuleName2]:io_priority:memory_priority:ideal_processor:grade
        ##
        ##   Field descriptions:
        ##     process_name     - Executable name (e.g.: game.exe)
        ##     priority         - Process priority class
        ##     job_affinity     - Kernel-enforced CPU affinity via Windows Job Object (prevents process and children from running on excluded CPUs). Use 0 to skip.
        ##     affinity         - Soft CPU affinity mask (per-process, not inherited by children)
        ##     cpuset           - Soft CPU preference via Windows CPU Sets
        ##     prime_cpus       - CPUs for prime thread scheduling (CPU-intensive threads). Optionally @prefix1;prefix2 to match start module names (default empty)
        ##     io_priority      - I/O priority level
        ##     memory_priority  - Memory page priority
        ##     ideal_processor  - Ideal CPU assignment based on thread start module. Format: *cpu_spec[@prefix1;prefix2] (default: 0)
        ##     grade            - Rule application frequency (default: 1). Rule runs every Nth loop
        ##
        ## ----------------------------------------------------------------------------
        ## CPU SPECIFICATION FORMATS
        ## ----------------------------------------------------------------------------
        ##   0           - Don't modify (keep current setting)
        ##   0-7         - CPU range: cores 0 through 7
        ##   0;4;8       - Individual CPUs: cores 0, 4, and 8
        ##   0-7;64-71   - Multiple ranges: for >64 core systems
        ##   7           - Single CPU: core 7 only (NOT a bitmask!)
        ##   0xFF        - Hex bitmask: legacy format, <=64 cores only
        ##   *alias      - Use predefined alias (e.g.: *pcore, *ecore)
        ##
        ##   NOTE: "7" means core 7, NOT a bitmask for cores 0-2.
        ##         Use "0x7" or "0-2" if you want cores 0, 1, and 2.
        ##
        ## ----------------------------------------------------------------------------
        ## PRIORITY LEVELS
        ## ----------------------------------------------------------------------------
        ##   priority:        none, idle, below normal, normal, above normal, high, real time
        ##   io_priority:     none, very low, low, normal, high (high requires admin)
        ##   memory_priority: none, very low, low, medium, below normal, normal
        ##
        ##   Use "none" to skip setting that attribute (keep Windows default).
        ##
        ## ----------------------------------------------------------------------------
        ## IDEAL PROCESSOR SYNTAX
        ## ----------------------------------------------------------------------------
        ##   Specifies preferred CPU for threads based on their start module.
        ##   The scheduler assigns ideal CPUs to top N threads by total CPU time
        ##   (where N = number of CPUs specified). Falls back to previous ideal CPU
        ##   when thread drops out of top N.
        ##
        ##   Format: *alias[@prefix1;prefix2;...]
        ##
        ##   Multi-segment (different CPUs for different modules):
        ##     *p@engine.dll*e@helper.dll  - Alias *p for engine, *e for helper
        ##
        ## ----------------------------------------------------------------------------
        ## PROCESS GROUPS
        ## ----------------------------------------------------------------------------
        ##   Group multiple processes with the same rule using { } syntax.
        ##   Group name is optional (for documentation/debugging only):
        ##
        ##   group_name {
        ##       process1.exe: process2.exe
        ##       process3.exe
        ##   }:priority:job_affinity:affinity:cpuset:prime_cpus[@prefixes]:io_priority:memory_priority:ideal_processor:grade
        ##
        ##   Single-line: browsers { chrome.exe: firefox.exe }:normal:0:*e:0:0:low:none:0:1
        ##   Anonymous:   { notepad.exe: calc.exe }:none:0:*e:0:0:low:none:0:1
        ##
        ## ============================================================================"#,
    ]
}

pub fn print_config_help() {
    for line in get_config_help_lines() {
        log!("{}", line);
    }
}

pub fn print_help_all() {
    *get_use_console!() = true;
    print_cli_help();
    log!("");
    print_config_help();
}
