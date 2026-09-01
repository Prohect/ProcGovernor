# Src Outline, **READ this by MULTIPLE calls if it's too large being outlined by first call**

<!--[Ln:m] -- node started line n(docs attached counted) ended line m-->

## src/apply.rs
- [L32:36]struct ApplyConfigResult {
    pub changes: Vec<String>,
    pub errors: Vec<String>,
}
- [L38]impl ApplyConfigResult
  - [L39:41]fn new() -> Self 
  - [L43:48]fn add_change(&mut self, change: String) 
  - [L50:54]fn add_error(&mut self, error: String) 
  - [L56:58]fn is_empty(&self) -> bool 
- [L61:68]fn get_handles(process_handle: &ProcessHandle) -> (Option<HANDLE>, Option<HANDLE>) 
- [L70:83]fn log_error_if_new(
    pid: u32,
    tid: u32,
    process_name: &str,
    operation: Operation,
    error_code: u32,
    apply_config_result: &mut ApplyConfigResult,
    format_msg: impl FnOnce() -> String,
) 
- [L85:131]fn apply_priority(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    process_handle: &ProcessHandle,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L133:165]fn apply_job_object_affinity(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    job_manager: &mut JobObjectManager,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L167:243]fn apply_affinity<'a>(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    current_mask: &mut usize,
    process_handle: &ProcessHandle,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L245:328]fn reset_thread_ideal_processors<'a>(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    cpus: &[u32],
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L330:433]fn apply_process_default_cpuset<'a>(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    process_handle: &ProcessHandle,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L435:521]fn apply_io_priority(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    process_handle: &ProcessHandle,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L523:610]fn apply_memory_priority(
    pid: u32,
    config: &ProcessLevelConfig,
    dry_run: bool,
    process_handle: &ProcessHandle,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L612:727]fn prefetch_all_thread_cycles<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    prime_scheduler: &mut PrimeThreadScheduler,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L729:817]fn apply_prime_threads<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    dry_run: bool,
    current_mask: &mut usize,
    process: &'a ProcessEntry,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L819:833]fn apply_prime_threads_select(
    pid: u32,
    prime_count: usize,
    tid_with_delta_cycles: &mut [(u32, u64, bool)],
    prime_core_scheduler: &mut PrimeThreadScheduler,
) 
- [L835:980]fn apply_prime_threads_promote(
    pid: u32,
    config: &ThreadLevelConfig,
    current_mask: &mut usize,
    tid_with_delta_cycles: &[(u32, u64, bool)],
    prime_core_scheduler: &mut PrimeThreadScheduler,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L982:1075]fn apply_prime_threads_demote<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    tid_with_delta_cycles: &[(u32, u64, bool)],
    prime_core_scheduler: &mut PrimeThreadScheduler,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L1077:1354]fn apply_ideal_processors<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    dry_run: bool,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    prime_scheduler: &mut PrimeThreadScheduler,
    apply_config_result: &mut ApplyConfigResult,
) 
- [L1356:1369]fn update_thread_stats(pid: u32, prime_scheduler: &mut PrimeThreadScheduler) 

## src/cli.rs
- [L4:30]struct CliArgs {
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
- [L32]impl CliArgs
  - [L33:39]fn new() -> Self 
- [L42:137]fn parse_args(args: &[String], cli: &mut CliArgs) -> Result<()> 
- [L139:167]fn print_help() 
- [L169:221]fn print_cli_help() 
- [L223:315]fn get_config_help_lines() -> Vec<&'static str> 
- [L317:403]fn get_v2_config_help_lines() -> Vec<&'static str> 
- [L405:409]fn print_config_help() 
- [L411:416]fn print_help_all() 

## src/collections.rs
- [L4:4]type HashMap<K, V> = FxHashMap<K, V>;
- [L5:5]type HashSet<V> = FxHashSet<V>;
- [L6:6]type List<E> = SmallVec<E>;
- [L9:9]const PIDS: usize = 256;
- [L10:10]const TIDS_FULL: usize = 96;
- [L11:11]const TIDS_CAPED: usize = 32;
- [L12:12]const CONSUMER_CPUS: usize = 32;
- [L13:13]const PENDING: usize = 16;

## src/config.rs
- [L16:21]struct PrimePrefix {
    pub prefix: String,
    pub cpus: Option<List<[u32; CONSUMER_CPUS]>>,
    pub thread_priority: ThreadPriority,
}
- [L23:27]struct IdealProcessorRule {
    pub cpus: List<[u32; CONSUMER_CPUS]>,
    pub prefixes: Vec<String>,
}
- [L29:40]struct ProcessLevelConfig {
    pub name: String,
    pub priority: ProcessPriority,
    pub job_object_affinity_spec: String,
    pub job_object_affinity_cpus: List<[u32; CONSUMER_CPUS]>,
    pub affinity_cpus: List<[u32; CONSUMER_CPUS]>,
    pub cpu_set_cpus: List<[u32; CONSUMER_CPUS]>,
    pub cpu_set_reset_ideal: bool,
    pub io_priority: IOPriority,
    pub memory_priority: MemoryPriority,
}
- [L41:48]struct ThreadLevelConfig {
    pub name: String,
    pub prime_threads_cpus: List<[u32; CONSUMER_CPUS]>,
    pub prime_threads_prefixes: Vec<PrimePrefix>,
    pub track_top_x_threads: i32,
    pub ideal_processor_rules: Vec<IdealProcessorRule>,
}
- [L50:55]struct ConfigConstants {
    pub min_active_streak: u8,
    pub keep_threshold: f64,
    pub entry_threshold: f64,
}
- [L57]impl Default for ConfigConstants
  - [L58:64]fn default() -> Self 
- [L67:115]fn parse_cpu_spec(s: &str) -> List<[u32; CONSUMER_CPUS]> 
- [L117:119]fn mask_to_cpu_indices(mask: u64) -> List<[u32; CONSUMER_CPUS]> 
- [L121:129]fn cpu_indices_to_mask(cpus: &[u32]) -> usize 
- [L131:161]fn format_cpu_indices(cpus: &[u32]) -> String 
- [L163:177]struct ConfigResult {
    pub process_level_configs: HashMap<u32, HashMap<String, ProcessLevelConfig>>,
    pub thread_level_configs: HashMap<u32, HashMap<String, ThreadLevelConfig>>,
    pub constants: ConfigConstants,
    pub constants_count: usize,
    pub aliases_count: usize,
    pub groups_count: usize,
    pub group_members_count: usize,
    pub process_rules_count: usize,
    pub redundant_rules_count: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub thread_level_configs_count: usize,
}
- [L179]impl ConfigResult
  - [L180:182]fn is_valid(&self) -> bool 
  - [L184:188]fn total_rules(&self) -> usize 
  - [L190:219]fn print_report(&self) 
- [L222:242]fn resolve_cpu_spec(
    spec: &str,
    field_name: &str,
    line_number: usize,
    cpu_aliases: &HashMap<String, List<[u32; CONSUMER_CPUS]>>,
    errors: &mut Vec<String>,
) -> List<[u32; CONSUMER_CPUS]> 
- [L244:250]fn collect_members(text: &str, members: &mut Vec<String>) 
- [L253:293]fn parse_constant(name: &str, value: &str, line_number: usize, result: &mut ConfigResult) 
- [L295:315]fn parse_alias(
    name: &str,
    value: &str,
    line_number: usize,
    cpu_aliases: &mut HashMap<String, List<[u32; CONSUMER_CPUS]>>,
    result: &mut ConfigResult,
) 
- [L317:386]fn parse_ideal_processor_spec(
    spec: &str,
    line_number: usize,
    cpu_aliases: &HashMap<String, List<[u32; CONSUMER_CPUS]>>,
    errors: &mut Vec<String>,
) -> Vec<IdealProcessorRule> 
- [L388:398]fn collect_group_block(lines: &[String], start_index: usize, first_line_content: &str) -> Option<(Vec<String>, Option<String>, usize)> 
- [L422:749]fn parse_and_insert_rules(
    members: &[String],
    rule_parts: &[&str],
    line_number: usize,
    cpu_aliases: &HashMap<String, List<[u32; CONSUMER_CPUS]>>,
    result: &mut ConfigResult,
) 
- [L751:837]fn read_config<P: AsRef<Path>>(path: P) -> ConfigResult 
- [L885:896]fn read_bleack_list<P: AsRef<Path>>(path: P) -> Result<Vec<String>> 
- [L898:902]fn read_utf16le_file(path: &str) -> Result<String> 
- [L904:908]fn parse_mask(s: &str) -> usize 
- [L910:1073]fn convert(in_file: Option<String>, out_file: Option<String>) 
- [L1075:1287]fn sort_and_group_config(in_file: Option<String>, out_file: Option<String>) 
- [L1289:1311]fn hotreload_blacklist(cli: &CliArgs, blacklist: &mut Vec<String>, last_blacklist_mod_time: &mut Option<std::time::SystemTime>) 
- [L1313:1346]fn hotreload_config(
    cli: &CliArgs,
    configs: &mut ConfigResult,
    last_config_mod_time: &mut Option<std::time::SystemTime>,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    process_level_applied: &mut List<[u32; PIDS]>,
    full_process_level_match: &mut bool,
) 

## src/error_codes.rs
- [L1:46]fn error_from_code_win32(code: u32) -> String 
- [L47:70]fn error_from_ntstatus(status: i32) -> String 

## src/event_trace.rs
- [L32:32]static ETW_SENDER: Lazy<Mutex<Option<Sender<EtwProcessEvent>>>> = Lazy::new(|| Mutex::new(None));
- [L34:34]static ETW_ACTIVE: AtomicBool = AtomicBool::new(false);
- [L67:71]struct EtwProcessEvent {
    pub pid: u32,
    pub is_start: bool,
}
- [L73:78]struct EtwProcessMonitor {
    control_handle: CONTROLTRACE_HANDLE,
    trace_handle: PROCESSTRACE_HANDLE,
    properties_buf: Vec<u8>,
    process_thread: Option<thread::JoinHandle<()>>,
}
- [L80]impl EtwProcessMonitor
  - [L81:196]fn start() -> Result<(Self, Receiver<EtwProcessEvent>), String> 
  - [L198:225]fn stop(&mut self) 
  - [L227:241]fn stop_existing_session(wide_name: &[u16]) 
- [L244]impl Drop for EtwProcessMonitor
  - [L245:247]fn drop(&mut self) 

## src/job_object.rs
- [L20:39]struct JobObjectManager {
    jobs: HashMap<(String, usize), HANDLE>,
}
- [L41]impl JobObjectManager
  - [L42:44]fn new() -> Self 
  - [L46:166]fn get_or_create_job(
        &mut self,
        spec: &str,
        cpu_indices: &[u32],
        pid: u32,
        process_name: &str,
        errors: &mut Vec<String>,
    ) -> Option<HANDLE> 
  - [L168:236]fn assign_process(&mut self, pid: u32, spec: &str, cpu_indices: &[u32], process_name: &str, errors: &mut Vec<String>) -> bool 
- [L239]impl Drop for JobObjectManager
  - [L240:246]fn drop(&mut self) 

## src/lib.rs
- [L1:1]mod apply;
- [L2:2]mod cli;
- [L3:3]mod collections;
- [L4:4]mod config;
- [L5:5]mod config3;
- [L6:6]mod engine3;
- [L7:7]mod error_codes;
- [L8:8]mod event_trace;
- [L9:9]mod job_object;
- [L10:10]mod logging;
- [L11:11]mod priority;
- [L12:12]mod process;
- [L13:13]mod scheduler;
- [L14:14]mod topology;
- [L15:15]mod winapi;

## src/logging.rs
- [L12:12]static FINDS_SET: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::default()));
- [L63:63]static USE_CONSOLE: Lazy<Mutex<bool>> = Lazy::new(|| Mutex::from(false));
- [L64:64]static DUST_BIN_MODE: Lazy<Mutex<bool>> = Lazy::new(|| Mutex::from(false));
- [L65:65]static LOCAL_TIME_BUFFER: Lazy<Mutex<DateTime<Local>>> = Lazy::new(|| Mutex::new(Local::now()));
- [L66:66]static LOG_FILE: Lazy<Mutex<File>> =
- [L68:68]static FIND_LOG_FILE: Lazy<Mutex<File>> =
- [L70:70]static FINDS_FAIL_SET: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::default()));
- [L71:71]static PID_MAP_FAIL_ENTRY_SET: Lazy<Mutex<HashMap<u32, HashMap<ApplyFailEntry, bool>>>> = Lazy::new(|| Mutex::new(HashMap::default()));
- [L73:100]enum Operation {
    OpenProcess2processQueryLimitedInformation,
    OpenProcess2processSetLimitedInformation,
    OpenProcess2processQueryInformation,
    OpenProcess2processSetInformation,
    OpenThread,
    SetPriorityClass,
    GetProcessAffinityMask,
    SetProcessAffinityMask,
    GetProcessDefaultCpuSets,
    SetProcessDefaultCpuSets,
    QueryThreadCycleTime,
    SetThreadSelectedCpuSets,
    SetThreadPriority,
    NtQueryInformationProcess2ProcessInformationIOPriority,
    NtSetInformationProcess2ProcessInformationIOPriority,
    GetProcessInformation2ProcessMemoryPriority,
    SetProcessInformation2ProcessMemoryPriority,
    SetThreadIdealProcessorEx,
    GetThreadIdealProcessorEx,
    CreateJobObject,
    SetInformationJobObject,
    AssignProcessToJobObject,
    OpenProcessForJobAssignment,
    InvalidHandle,
}
- [L101:107]struct ApplyFailEntry {
    tid: u32,
    process_name: String,
    operation: Operation,
    error_code: u32,
}
- [L109:152]fn is_new_error(pid: u32, tid: u32, process_name: &str, operation: Operation, error_code: u32) -> bool 
- [L154:175]fn purge_fail_map(pids_and_names: &[(u32, &str)]) 
- [L177:186]fn get_log_path(suffix: &str) -> PathBuf 
- [L188:198]fn log_message(args: &str) 
- [L200:206]fn log_pure_message(args: &str) 
- [L208:215]fn log_to_find(msg: &str) 
- [L217:226]fn log_process_find(process_name: &str) 

## src/main.rs
- [L51:76]fn apply_process_level<'a>(
    pid: u32,
    config: &ProcessLevelConfig,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    job_manager: &mut JobObjectManager,
    apply_configs: &mut ApplyConfigResult,
) 
- [L78:119]fn apply_thread_level<'a>(
    pid: u32,
    config: &ThreadLevelConfig,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    process: &'a ProcessEntry,
    threads: &impl Fn() -> &'a HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    apply_configs: &mut ApplyConfigResult,
) 
- [L121:173]fn apply_config(
    cli: &CliArgs,
    configs: &ConfigResult,
    prime_core_scheduler: &mut PrimeThreadScheduler,
    job_manager: &mut JobObjectManager,
    process_level_applied: &mut smallvec::SmallVec<[u32; PIDS]>,
    thread_level_applied: &mut smallvec::SmallVec<[u32; PENDING]>,
    grade: &u32,
    pid: &u32,
    name: &&str,
    process_level_config: &ProcessLevelConfig,
    process: &ProcessEntry,
    runtime3: Option<&engine3::Runtime3>,
    ledger: Option<&engine3::ledger::CoreLedger>,
    engine3_state: &mut Engine,
) 
- [L175:189]fn log_apply_results(pid: &u32, name: &String, result: ApplyConfigResult) 
- [L191:283]fn process_logs(configs: &ConfigResult, blacklist: &[String], logs_path: Option<&str>, output_file: Option<&str>) 
- [L285:322]fn process_find(cli: &CliArgs, configs: &ConfigResult, blacklist: &[String]) -> Result<(), windows::core::Error> 
- [L324:745]fn main() -> windows::core::Result<()> 

## src/priority.rs
- [L7:16]enum ProcessPriority {
    None,
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
    Realtime,
}
- [L18]impl ProcessPriority
  - [L29:35]fn as_str(&self) -> &'static str 
  - [L37:39]fn as_win_const(&self) -> Option<PROCESS_CREATION_FLAGS> 
  - [L41:48]fn from_str(s: &str) -> Self 
  - [L50:56]fn from_win_const(val: u32) -> &'static str 
- [L59:66]enum IOPriority {
    None,
    VeryLow,
    Low,
    Normal,
    High,
}
- [L68]impl IOPriority
  - [L77:83]fn as_str(&self) -> &'static str 
  - [L85:87]fn as_win_const(&self) -> Option<u32> 
  - [L89:96]fn from_str(s: &str) -> Self 
  - [L98:104]fn from_win_const(val: u32) -> &'static str 
- [L107:109]struct MemoryPriorityInformation(pub u32);
- [L111:119]enum MemoryPriority {
    None,
    VeryLow,
    Low,
    Medium,
    BelowNormal,
    Normal,
}
- [L121]impl MemoryPriority
  - [L131:137]fn as_str(&self) -> &'static str 
  - [L139:141]fn as_win_const(&self) -> Option<MEMORY_PRIORITY> 
  - [L143:150]fn from_str(s: &str) -> Self 
  - [L152:158]fn from_win_const(val: u32) -> &'static str 
- [L161:174]enum ThreadPriority {
    None,
    ErrorReturn,
    ModeBackgroundBegin,
    ModeBackgroundEnd,
    Idle,
    Lowest,
    BelowNormal,
    Normal,
    AboveNormal,
    Highest,
    TimeCritical,
}
- [L176]impl ThreadPriority
  - [L191:197]fn as_str(&self) -> &'static str 
  - [L199:201]fn as_win_const(&self) -> Option<i32> 
  - [L203:210]fn from_str(s: &str) -> Self 
  - [L212:218]fn from_win_const(val: i32) -> Self 
  - [L220:235]fn boost_one(&self) -> Self 
  - [L237:239]fn to_thread_priority_struct(self) -> THREAD_PRIORITY 

## src/process.rs
- [L8:8]static SNAPSHOT_BUFFER: Lazy<Mutex<Vec<u8>>> = Lazy::new(|| Mutex::new(vec![0u8; 32]));
- [L10:10]static PID_TO_PROCESS_MAP: Lazy<Mutex<HashMap<u32, ProcessEntry>>> = Lazy::new(|| Mutex::new(HashMap::default()));
- [L12:16]struct ProcessSnapshot<'a> {
    buffer: &'a mut Vec<u8>,
    pub pid_to_process: &'a mut HashMap<u32, ProcessEntry>,
}
- [L18]impl<'a> ProcessSnapshot<'a>
  - [L19:67]fn take(buffer: &'a mut Vec<u8>, pid_to_process: &'a mut HashMap<u32, ProcessEntry>) -> Result<Self, i32> 
- [L70:75]struct ProcessEntry {
    pub process: SYSTEM_PROCESS_INFORMATION,
    threads_base_ptr: usize,
    name: String,
}
- [L82]impl ProcessEntry
  - [L83:89]fn new(process: SYSTEM_PROCESS_INFORMATION, threads_base_ptr: *const SYSTEM_THREAD_INFORMATION) -> Self 
  - [L91:106]fn get_threads(&self) -> HashMap<u32, SYSTEM_THREAD_INFORMATION> 
  - [L108:111]fn get_name(&self) -> &str 
  - [L113:125]fn get_name_original_case(&self) -> String 
  - [L127:130]fn pid(&self) -> u32 
  - [L132:135]fn thread_count(&self) -> u32 

## src/scheduler.rs
- [L13:17]struct PrimeThreadScheduler {
    pub pid_to_process_stats: HashMap<u32, ProcessStats>,
    pub constants: ConfigConstants,
}
- [L19]impl PrimeThreadScheduler
  - [L20:25]fn new(constants: ConfigConstants) -> Self 
  - [L27:29]fn reset_alive(&mut self) 
  - [L31:33]fn set_alive(&mut self, pid: u32) 
  - [L35:39]fn set_tracking_info(&mut self, pid: u32, track_top_x_threads: i32, process_name: String) 
  - [L41:49]fn get_thread_stats(&mut self, pid: u32, tid: u32) -> &mut ThreadStats 
  - [L51:80]fn update_active_streaks(&mut self, pid: u32, tid_with_delta_cycles: &[(u32, u64)]) 
  - [L82:129]fn select_top_threads_with_hysteresis(
        &mut self,
        pid: u32,
        tid_with_delta_cycles: &mut [(u32, u64, bool)],
        slot_count: usize,
        is_currently_assigned: fn(&ThreadStats) -> bool,
    ) 
  - [L131:185]fn drop_process_by_pid(&mut self, pid: &u32) 
- [L188:196]struct ProcessStats {
    pub alive: bool,
    pub tid_to_thread_stats: HashMap<u32, ThreadStats>,
    pub track_top_x_threads: i32,
    pub process_name: String,
    pub process_id: u32,
}
- [L198]impl ProcessStats
  - [L199:207]fn new(process_id: u32) -> Self 
- [L210]impl Default for ProcessStats
  - [L211:213]fn default() -> Self 
- [L216:227]struct IdealProcessorState {
    pub current_group: u16,
    pub current_number: u8,
    pub previous_group: u16,
    pub previous_number: u8,
    pub is_assigned: bool,
}
- [L229]impl IdealProcessorState
  - [L230:238]fn new() -> Self 
- [L241]impl Default for IdealProcessorState
  - [L242:244]fn default() -> Self 
- [L247:272]struct ThreadStats {
    pub last_total_time: i64,
    pub cached_total_time: i64,
    pub last_cycles: u64,
    pub cached_cycles: u64,
    pub handle: Option<ThreadHandle>,
    pub pinned_cpu_set_ids: List<[u32; CONSUMER_CPUS]>,
    pub active_streak: u8,
    pub start_address: usize,
    pub original_priority: Option<ThreadPriority>,
    pub last_system_thread_info: Option<SYSTEM_THREAD_INFORMATION>,
    pub ideal_processor: IdealProcessorState,
    pub process_id: u32,
}
- [L274]impl fmt::Debug for ThreadStats
  - [L275:287]fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
- [L290]impl ThreadStats
  - [L291:306]fn new(process_id: u32) -> Self 
- [L309]impl Default for ThreadStats
  - [L310:312]fn default() -> Self 

## src/topology.rs
- [L14:18]enum CoreClass {
    P,
    E,
}
- [L20:27]struct PhysCore {
    pub logical_indices: Vec<u32>,
    pub efficiency_class: u8,
    pub class: CoreClass,
    pub group: u16,
}
- [L29:34]struct Topology {
    pub logical_count: u32,
    pub groups: u16,
    pub cores: Vec<PhysCore>,
}
- [L36:43]struct RawCore {
    logical_indices: Vec<u32>,
    efficiency_class: u8,
    group: u16,
}
- [L45]impl Topology
  - [L46:61]fn detect() -> Topology 
  - [L63:66]fn pcores(&self) -> Vec<u32> 
  - [L68:72]fn ecores(&self) -> Vec<u32> 
  - [L74:77]fn all(&self) -> Vec<u32> 
  - [L79:88]fn indices_of(&self, class: CoreClass) -> Vec<u32> 
- [L91:119]fn finish(logical_count: u32, entries: &[(u16, u8)], raw: Vec<RawCore>) -> Topology 
- [L121:134]fn fallback(logical_count: u32, entries: &[(u16, u8)]) -> Topology 
- [L136:192]fn detect_cores(entries: &[(u16, u8)]) -> Option<Vec<RawCore>> 
- [L194:227]fn print_report() 

## src/winapi.rs
- [L73:78]struct CpuSetData {
    id: u32,
    group: u16,
    logical_processor_index: u8,
}
- [L80:87]struct ProcessHandle {
    pub r_limited_handle: HANDLE,
    pub r_handle: Option<HANDLE>,
    pub w_limited_handle: HANDLE,
    pub w_handle: Option<HANDLE>,
}
- [L89]impl Drop for ProcessHandle
  - [L90:105]fn drop(&mut self) 
- [L108:207]fn get_process_handle(pid: u32, process_name: &str) -> Option<ProcessHandle> 
- [L209:216]struct ThreadHandle {
    pub r_limited_handle: HANDLE,
    pub r_handle: HANDLE,
    pub w_limited_handle: HANDLE,
    pub w_handle: HANDLE,
}
- [L218]impl Drop for ThreadHandle
  - [L219:238]fn drop(&mut self) 
- [L241:282]fn get_thread_handle(tid: u32, pid: u32, process_name: &str) -> Option<ThreadHandle> 
- [L284:312]fn try_open_thread(pid: u32, tid: u32, process_name: &str, access: THREAD_ACCESS_RIGHTS, internal_op_code: u32) -> HANDLE 
- [L324:324]static CPU_SET_INFORMATION: Lazy<Mutex<Vec<CpuSetData>>> = Lazy::new(|| {
- [L365:367]fn get_cpu_set_information() -> &'static Mutex<Vec<CpuSetData>> 
- [L369:383]fn cpuset_group_and_indices() -> Vec<(u16, u8)> 
- [L385:402]fn cpusetids_from_indices(cpu_indices: &[u32]) -> List<[u32; CONSUMER_CPUS]> 
- [L404:418]fn cpusetids_from_mask(mask: usize) -> List<[u32; CONSUMER_CPUS]> 
- [L420:436]fn indices_from_cpusetids(cpuids: &[u32]) -> List<[u32; CONSUMER_CPUS]> 
- [L438:454]fn mask_from_cpusetids(cpuids: &[u32]) -> usize 
- [L456:462]fn filter_indices_by_mask(cpu_indices: &[u32], affinity_mask: usize) -> List<[u32; CONSUMER_CPUS]> 
- [L464:493]fn is_running_as_admin() -> bool 
- [L495:528]fn request_uac_elevation(console: bool) -> io::Result<()> 
- [L530:573]fn enable_debug_privilege(no_debug_priv: bool) 
- [L575:617]fn enable_inc_base_priority_privilege(no_inc_base_priority: bool) 
- [L619:671]fn is_affinity_unset(pid: u32, process_name: &str) -> bool 
- [L673:692]fn get_thread_start_address(thread_handle: HANDLE) -> usize 
- [L694:705]fn set_thread_ideal_processor_ex(thread_handle: HANDLE, group: u16, number: u8) -> Result<PROCESSOR_NUMBER, Error> 
- [L707:713]fn get_thread_ideal_processor_ex(thread_handle: HANDLE) -> Result<PROCESSOR_NUMBER, Error> 
- [L716:716]static MODULE_CACHE: Lazy<Mutex<HashMap<u32, Vec<(usize, usize, String)>>>> = Lazy::new(|| Mutex::new(HashMap::default()));
- [L718:744]fn resolve_address_to_module(pid: u32, address: usize) -> String 
- [L746:749]fn drop_module_cache(pid: u32) 
- [L751:801]fn terminate_child_processes() 
- [L803:856]fn enumerate_process_modules(pid: u32) -> Vec<(usize, usize, String)> 
- [L858:868]fn win_unicode_string_to_string(s: &UNICODE_STRING) -> String 
- [L869:886]fn set_timer_resolution(cli: &CliArgs) 

