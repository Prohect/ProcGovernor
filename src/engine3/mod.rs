//! v3 pool engine (DESIGN_V3.md step 4), split decide/do:
//!
//! - `select`: pure, handle-free decision core (hysteresis selection,
//!   two-tier round-robin placement, demote diff). Fully unit-tested.
//! - `ledger`: global phys-core -> owning (pid, pool) map, rebuilt every loop.
//! - `stats`: per-(pid, tid) runtime state (handles, cycles, streaks,
//!   placements) plus the cycle prefetch and the track=N exit report.
//! - `actuate`: executes decisions against Windows, keep-pass = zero syscalls.
//!
//! This module root owns the glue between the v3 config and the existing v2
//! machinery: the translation of process-level fields into the legacy
//! ConfigResult/grade buckets (so apply_process_level is reused verbatim),
//! the per-loop ledger build, and the v3 hot-reload path.

pub mod actuate;
pub mod ideal;
pub mod ledger;
pub mod select;
pub mod stats;

use crate::{
    apply::ApplyConfigResult,
    cli::CliArgs,
    collections::{HashMap, HashSet, List, PIDS},
    config::{ConfigResult, ProcessLevelConfig, format_cpu_indices},
    config3::{self, Builtins, Hysteresis, Pool},
    log,
    priority::{IOPriority, MemoryPriority, ProcessPriority},
    topology::Topology,
    winapi::{drop_module_cache, filter_indices_by_mask, get_process_handle},
};
use ledger::CoreLedger;
use ntapi::{ntexapi::SYSTEM_THREAD_INFORMATION, ntkeapi};
use select::{FreeCore, Tier};
use std::{fs::metadata, time::SystemTime};
use windows::Win32::System::Threading::GetProcessAffinityMask;

pub use stats::Engine;

/// One v3 rule reduced to what the thread-level runtime needs. Kept in file
/// (declaration) order inside Runtime3::rules: that order defines both pool
/// pick order within a process and ledger claim order across processes
/// (design 3.2 rules 1 and 2).
#[derive(Debug, Clone)]
pub struct Rule3 {
    pub names: Vec<String>,
    pub every: u32,
    pub track: u32,
    /// Pools in declaration order; earlier pools pick first.
    pub pools: Vec<Pool>,
    /// Ideal hint rules in declaration order; applied after pools (design 4).
    pub ideals: Vec<config3::IdealRule>,
}

/// The v3 runtime next to the translated ConfigResult: pool rules, global
/// hysteresis defaults, and the detected topology (fixed for the process
/// lifetime - cpu hot-add is not a scenario this tool targets).
#[derive(Debug)]
pub struct Runtime3 {
    pub rules: Vec<Rule3>,
    pub hyst: Hysteresis,
    pub topo: Topology,
}

impl Runtime3 {
    /// The rule owning a process name. Duplicate names resolve last-wins in
    /// the parser, so at most one rule can contain a given name.
    pub fn rule_for(&self, name: &str) -> Option<&Rule3> {
        self.rules.iter().find(|r| r.names.iter().any(|n| n == name))
    }
}

/// Output of a successful v3 load: the engine-facing runtime plus the
/// process-level translation that the existing main loop already knows how
/// to drive (grade buckets keyed by `every`).
#[derive(Debug)]
pub struct Loaded3 {
    pub runtime: Runtime3,
    pub configs: ConfigResult,
}

/// Loads and parses a v3 config file, prints the parse report, and on
/// success translates it. Err(LoadFailed) means the report already showed
/// the errors; the caller just bails out (initial load) or keeps the
/// previous configuration (hot reload). The marker struct carries no data
/// but keeps the error type meaningful (and off clippy's result_unit_err).
#[derive(Debug)]
pub struct LoadFailed;

pub fn load(path: &str) -> Result<Loaded3, LoadFailed> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            log!("✗ Cannot open config file: {}", e);
            return Err(LoadFailed);
        }
    };
    let topo = Topology::detect();
    let builtins = Builtins::from_topology(&topo);
    let cfg = config3::parse(&content, &builtins);
    cfg.print_report();
    if !cfg.is_valid() {
        return Err(LoadFailed);
    }
    Ok(translate(&cfg, topo))
}

/// Splits a parsed v3 config into the legacy process-level ConfigResult and
/// the engine3 rule list. A ProcessLevelConfig is emitted for EVERY rule
/// name, even when the rule carries no process-level fields: the main loop
/// matches processes through these buckets, and pool/track-only rules must
/// still be discovered there (the all-defaults config applies nothing).
fn translate(cfg: &config3::Config, topo: Topology) -> Loaded3 {
    let mut configs = ConfigResult::default();
    let mut rules = Vec::with_capacity(cfg.rules.len());
    for rule in &cfg.rules {
        for name in &rule.names {
            let plc = ProcessLevelConfig {
                name: name.clone(),
                priority: rule.prio.unwrap_or(ProcessPriority::None),
                // v2 keys job objects by their raw spec string; the formatted
                // cpu set is an equally stable, collision-free key.
                job_object_affinity_spec: rule.job.as_ref().map(|c| format_cpu_indices(c)).unwrap_or_default(),
                job_object_affinity_cpus: rule.job.clone().unwrap_or_default().into_iter().collect(),
                affinity_cpus: rule.aff.clone().unwrap_or_default().into_iter().collect(),
                cpu_set_cpus: rule.set.clone().unwrap_or_default().into_iter().collect(),
                cpu_set_reset_ideal: rule.reset_ideal,
                io_priority: rule.io.unwrap_or(IOPriority::None),
                memory_priority: rule.mem.unwrap_or(MemoryPriority::None),
            };
            configs
                .process_level_configs
                .entry(rule.every)
                .or_default()
                .insert(name.clone(), plc);
        }
        rules.push(Rule3 {
            names: rule.names.clone(),
            every: rule.every,
            track: rule.track.unwrap_or(0),
            pools: rule.pools.clone(),
            ideals: rule.ideals.clone(),
        });
    }
    Loaded3 {
        runtime: Runtime3 {
            rules,
            hyst: cfg.constants,
            topo,
        },
        configs,
    }
}

/// Builds this loop's core ledger. Claims follow rule declaration order, and
/// pids sharing one rule claim in pid order so the result does not depend on
/// snapshot map iteration order. Only pools of live processes claim cores -
/// the ledger is rebuilt every loop, so a process exit frees its cores for
/// later pools with zero incremental bookkeeping (ledger.rs docs).
pub fn build_ledger(rules: &[Rule3], topo: &Topology, pids_and_names: &[(u32, &str)]) -> CoreLedger {
    let mut claims: Vec<(u32, usize, Vec<usize>)> = Vec::new();
    for rule in rules {
        if rule.pools.is_empty() {
            continue;
        }
        let mut pids: Vec<u32> = pids_and_names
            .iter()
            .filter_map(|&(pid, name)| rule.names.iter().any(|n| n == name).then_some(pid))
            .collect();
        pids.sort_unstable();
        for pid in pids {
            for (pool_idx, pool) in rule.pools.iter().enumerate() {
                let declared = ledger::cores_of_pool(topo, &pool.cpus);
                // Claim only the pool's tier-1 footprint, not the whole
                // declared set: "cores taken by a pool" (design 3.2 rule 2)
                // is what its placement actually occupies. Claiming the whole
                // set starved every later overlapping pool (live e2e: two
                // pools on (16,17,18), the n=1 pool reserved all three and the
                // second pool logged "no free cores"), and the ordered
                // carve-out pattern depends on an exclusive n=1 pool leaving
                // the rest. Placement fills free cores lowest-first
                // (select::place ties break to the lowest free position), so
                // the FIRST `needed` declared cores are the ones that will
                // actually be occupied.
                let needed = select::tier1_cores_needed(pool, declared.len());
                claims.push((pid, pool_idx, declared.into_iter().take(needed).collect()));
            }
        }
    }
    CoreLedger::build(&claims)
}

/// Runs one rule's thread-level work for one process for one loop: prefetch
/// cycle counters, then per pool (declaration order) select -> place ->
/// actuate, and finally demote whatever fell out of every pool's selection.
///
/// Pool cores are filtered by the process's CURRENT affinity mask (v2's
/// filter_indices_by_mask pattern): pinning a thread to logicals the process
/// may not run on would silently confine it to the intersection, so the pool
/// pretends those cores do not exist. Mask 0 (query failed) means no
/// filtering, mirroring v2. Ledger claims are NOT mask-filtered (they are
/// built from declarations in build_ledger): a process that narrows its own
/// affinity does not donate its declared cores to later pools.
///
/// The default n of a starved/masked pool is computed over the cores the
/// pool can actually use this loop (mask-filtered declared cores, before
/// ledger subtraction): the design defines n over `C = cores in cpus`, and
/// the mask is what turns declared cpus into usable ones. The ledger's share
/// is then expressed purely through tier-1 capacity (select.rs uniform
/// overflow rule), never by shrinking n.
#[allow(clippy::too_many_arguments)]
pub fn apply_rule(
    pid: u32,
    name: &str,
    rule: &Rule3,
    runtime: &Runtime3,
    ledger: &CoreLedger,
    engine: &mut Engine,
    threads_map: &HashMap<u32, SYSTEM_THREAD_INFORMATION>,
    dry_run: bool,
    result: &mut ApplyConfigResult,
) {
    engine.set_alive(pid);
    if rule.track != 0 {
        engine.set_tracking(pid, rule.track, name);
    }
    // Module strings feed the pools' on= filters and the log lines. Modules
    // load and unload over the process lifetime, so the resolution cache is
    // rebuilt once per loop - the same refresh v2 does before its
    // thread-level apply.
    drop_module_cache(pid);
    let mut current_mask: usize = 0;
    if let Some(process_handle) = get_process_handle(pid, name) {
        let mut system_mask: usize = 0;
        let r_handle = process_handle.r_handle.unwrap_or(process_handle.r_limited_handle);
        let _ = unsafe { GetProcessAffinityMask(r_handle, &mut current_mask, &mut system_mask) };
    }
    let global_hyst = engine.hyst;
    let state = engine.set_alive(pid);
    stats::prefetch_cycles(pid, name, threads_map, state, result);
    let deltas = stats::measured_deltas(state);
    // Module resolution walks the process module list; skip it entirely when
    // no pool filters on modules.
    let needs_modules = rule.pools.iter().any(|p| !p.on.is_empty()) || rule.ideals.iter().any(|i| !i.on.is_empty());
    let measured: Vec<(u32, u64, String)> = deltas
        .iter()
        .map(|&(tid, delta)| {
            let module = if needs_modules {
                state.threads.get(&tid).map(|ts| stats::module_of(pid, ts)).unwrap_or_default()
            } else {
                String::new()
            };
            (tid, delta, module)
        })
        .collect();
    let delta_of: HashMap<u32, u64> = deltas.iter().copied().collect();
    // Snapshot of placements at loop start: candidates of later pools must
    // not see threads earlier pools own, and the demote diff at the end
    // compares against this pre-decision state.
    let placed_at_start: HashMap<u32, usize> = state.placed.iter().map(|(&tid, p)| (tid, p.pool_idx)).collect();
    let mut placed_pool = placed_at_start.clone();
    let mut selected_all: HashSet<u32> = HashSet::default();
    let live = stats::live_tids(threads_map);

    for (pool_idx, pool) in rule.pools.iter().enumerate() {
        let filtered_cpus: Vec<u32> = if current_mask != 0 {
            filter_indices_by_mask(&pool.cpus, current_mask).into_iter().collect()
        } else {
            pool.cpus.clone()
        };
        let declared = ledger::cores_of_pool(&runtime.topo, &filtered_cpus);
        let free_idxs = ledger.free_cores(&declared, pid, pool_idx);
        if free_idxs.is_empty() {
            state.log_starved_once(pid, pool_idx, name, declared.len());
            continue;
        }
        let free: Vec<FreeCore> = free_idxs
            .iter()
            .map(|&core_idx| {
                let logicals = &runtime.topo.cores[core_idx].logical_indices;
                FreeCore {
                    core_idx,
                    logicals: if current_mask != 0 {
                        filter_indices_by_mask(logicals, current_mask).into_iter().collect()
                    } else {
                        logicals.clone()
                    },
                }
            })
            .collect();
        // The parser already merged global defaults into per-pool overrides.
        let hyst = pool.hyst.unwrap_or(global_hyst);
        // Starvation signal for this pool's tier-2 floaters (select.rs
        // Cand::starved): a floater shares cores with the pool's BOOSTED
        // tier-1 threads at its original priority, so on saturated cores its
        // measured delta collapses purely because of its own placement, and
        // without this exemption the keep-pass ejects it and the next loop
        // re-promotes it - an endless 1-loop oscillation (observed live in
        // scenario C: ratio=2.7 on 2 cores with 5x100% threads). The thread
        // snapshot's scheduler state is the only signal separating that from
        // genuine idleness: runnable (Ready/Running/Standby/DeferredReady)
        // means starved-by-placement, Waiting means really idle. Sourced from
        // the loop's own snapshot, so no extra syscalls.
        let mut starved: HashSet<u32> = HashSet::default();
        for (&tid, p) in &state.placed {
            let runnable = threads_map.get(&tid).is_some_and(|info| {
                // ntapi's ENUM! makes KTHREAD_STATE a u32 alias with
                // module-scope constants, hence plain const patterns.
                matches!(
                    info.ThreadState,
                    ntkeapi::Ready | ntkeapi::Running | ntkeapi::Standby | ntkeapi::DeferredReady
                )
            });
            if p.pool_idx == pool_idx && matches!(p.tier, Tier::Tier2) && runnable {
                starved.insert(tid);
            }
        }
        let mut cands = select::build_candidates(&measured, &placed_pool, pool_idx, &pool.on, &starved);
        let n = select::pool_n(pool, declared.len());
        let selected = {
            let streaks = state.streaks.entry(pool_idx).or_default();
            let cand_deltas: Vec<(u32, u64)> = cands.iter().map(|c| (c.tid, c.delta)).collect();
            select::update_streaks(streaks, &cand_deltas, &hyst);
            select::select_top(&mut cands, streaks, n, &hyst)
        };
        let current: HashMap<u32, Vec<u32>> = state
            .placed
            .iter()
            .filter(|(_, p)| p.pool_idx == pool_idx)
            .filter_map(|(&tid, p)| match &p.tier {
                Tier::Tier1(slots) => Some((tid, slots.clone())),
                Tier::Tier2 => None,
            })
            .collect();
        let placements = select::place(&selected, pool.ratio, pool.span, &free, &current);
        actuate::apply_pool(pid, name, pool_idx, pool, &free, &placements, &delta_of, state, dry_run, result);
        for &(tid, _) in &placements {
            placed_pool.insert(tid, pool_idx);
            selected_all.insert(tid);
        }
    }

    // Ideal hints run after pools: they are an independent soft layer (v2
    // parity) and may deliberately target pool-pinned threads - cs2's config
    // hints the cs2.exe thread's preferred core INSIDE its pool-pinned set.
    // Pool placement state therefore plays no role in ideal candidacy.
    for (ideal_idx, irule) in rule.ideals.iter().enumerate() {
        if irule.cpus.is_empty() {
            continue;
        }
        let hyst = irule.hyst.unwrap_or(global_hyst);
        let mut assigned = state.ideal_assigned.remove(&ideal_idx).unwrap_or_default();
        let mut cands: Vec<select::Cand> = measured
            .iter()
            .filter_map(|&(tid, delta, ref module)| {
                if !irule.on.is_empty() && !irule.on.iter().any(|(p, _)| module.starts_with(p.as_str())) {
                    return None;
                }
                Some(select::Cand {
                    tid,
                    delta,
                    placed: assigned.contains_key(&tid),
                    starved: false,
                })
            })
            .collect();
        let selected = {
            let streaks = state.ideal_streaks.entry(ideal_idx).or_default();
            let cand_deltas: Vec<(u32, u64)> = cands.iter().map(|c| (c.tid, c.delta)).collect();
            select::update_streaks(streaks, &cand_deltas, &hyst);
            select::select_top(&mut cands, streaks, irule.cpus.len(), &hyst)
        };
        let (assigns, releases) = ideal::decide_ideal(&selected, &irule.cpus, &assigned, &live);
        ideal::apply_ideal(
            pid,
            name,
            &irule.cpus,
            &assigns,
            &releases,
            &mut assigned,
            &mut state.threads,
            dry_run,
            result,
        );
        state.ideal_assigned.insert(ideal_idx, assigned);
    }

    let demoted = select::demote_diff(&placed_at_start, &selected_all, &live);
    actuate::apply_demotes(pid, name, &demoted, state, dry_run, result);
    stats::commit_stats(state);
}

/// v3 counterpart of config::hotreload_config (the v2 hotreload must not run
/// for v3 files). On success the WHOLE engine3 state is reset - handles,
/// placements, streaks - because placement bookkeeping references pool
/// indices of the OLD config, and carrying it into the NEW one would
/// misattribute keep/demote decisions. The price: every pin is re-decided
/// from scratch (streak warm-up included), and pins of threads that are
/// never re-selected linger in the OS until the process exits. Accepted per
/// DESIGN_V3.md step 4 ("full engine3 state reset on reload").
#[allow(clippy::too_many_arguments)]
pub fn hotreload(
    cli: &CliArgs,
    configs: &mut ConfigResult,
    runtime3: &mut Option<Runtime3>,
    engine: &mut Engine,
    last_config_mod_time: &mut Option<SystemTime>,
    process_level_applied: &mut List<[u32; PIDS]>,
    full_process_level_match: &mut bool,
) {
    if let Ok(metadata) = metadata(&cli.config_file_name)
        && let Ok(mod_time) = metadata.modified()
        && Some(mod_time) != *last_config_mod_time
    {
        *last_config_mod_time = Some(mod_time);
        log!("Configuration file '{}' changed, reloading...", cli.config_file_name);
        // A file that lost its '@version = 3' fails the v3 parse, which keeps
        // the previous configuration - runtime mode never flips mid-run.
        match load(&cli.config_file_name) {
            Ok(loaded) => {
                let rules = loaded.runtime.rules.len();
                *engine = Engine::new(loaded.runtime.hyst);
                *runtime3 = Some(loaded.runtime);
                *configs = loaded.configs;
                log!("Configuration reload complete: {} rules loaded.", rules);
                process_level_applied.clear(); // new rules must re-apply to already-matched processes
                *full_process_level_match = true;
            }
            Err(_) => {
                log!(
                    "Configuration file '{}' has errors, keeping previous configuration.",
                    cli.config_file_name
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::{CoreClass, PhysCore};

    fn builtins() -> Builtins {
        Builtins {
            pcores: vec![0, 1, 2, 3],
            ecores: vec![4, 5],
            all: vec![0, 1, 2, 3, 4, 5],
        }
    }

    fn topo() -> Topology {
        // One synthetic core per logical cpu; enough for ledger tests.
        Topology {
            logical_count: 6,
            groups: 1,
            cores: (0..6)
                .map(|i| PhysCore {
                    logical_indices: vec![i],
                    efficiency_class: if i < 4 { 1 } else { 0 },
                    class: if i < 4 { CoreClass::P } else { CoreClass::E },
                    group: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn translate_splits_process_level_and_pools() {
        let cfg = config3::parse(
            "@version = 3\n\
             game.exe: prio=high; aff=pcores; every=2; track=4; prime+={ n=1; cpus=pcores }\n\
             chrome.exe: io=low\n",
            &builtins(),
        );
        assert!(cfg.is_valid(), "errors: {:?}", cfg.errors);
        let loaded = translate(&cfg, topo());
        // Process level lands in the `every` grade bucket.
        let game = &loaded.configs.process_level_configs[&2]["game.exe"];
        assert_eq!(game.priority, ProcessPriority::High);
        assert_eq!(game.affinity_cpus.as_slice(), &[0, 1, 2, 3]);
        let chrome = &loaded.configs.process_level_configs[&1]["chrome.exe"];
        assert_eq!(chrome.io_priority, IOPriority::Low);
        // Pools and track stay with the engine-facing rule.
        let rule = loaded.runtime.rule_for("game.exe").unwrap();
        assert_eq!(rule.pools.len(), 1);
        assert_eq!(rule.track, 4);
        assert_eq!(rule.every, 2);
        assert!(loaded.runtime.rule_for("chrome.exe").unwrap().pools.is_empty());
        // Global defaults carry over.
        assert_eq!(loaded.runtime.hyst, Hysteresis::default());
    }

    #[test]
    fn ledger_claims_follow_declaration_order_then_pid_order() {
        let cfg = config3::parse(
            "@version = 3\n\
             a.exe: prime+={ cpus=(0,1) }\n\
             b.exe: prime+={ cpus=(1,2) }\n",
            &builtins(),
        );
        assert!(cfg.is_valid(), "errors: {:?}", cfg.errors);
        let loaded = translate(&cfg, topo());
        // pids intentionally unordered in the snapshot; a.exe(9) still claims
        // before b.exe(3) because rule order dominates, and same-rule pids
        // claim in pid order.
        let ledger = build_ledger(&loaded.runtime.rules, &loaded.runtime.topo, &[(3, "b.exe"), (9, "a.exe")]);
        assert_eq!(ledger.free_cores(&[0, 1], 9, 0), vec![0, 1]);
        assert_eq!(ledger.free_cores(&[1, 2], 3, 0), vec![2]);
        // Dead pids no longer claim: without a.exe live, b.exe gets core 1.
        let ledger = build_ledger(&loaded.runtime.rules, &loaded.runtime.topo, &[(3, "b.exe")]);
        assert_eq!(ledger.free_cores(&[1, 2], 3, 0), vec![1, 2]);
    }
}
