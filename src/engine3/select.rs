//! Pure pool decision core (DESIGN_V3.md 3.1, 3.2): candidate building,
//! hysteresis selection, and two-tier deal-ring placement. Everything here
//! is handle-free and syscall-free so the whole decision path is unit-testable;
//! the actuators in actuate.rs only execute what these functions return.

use crate::{
    collections::{HashMap, HashSet},
    config3::{Hysteresis, Pool, PrioPolicy},
    priority::ThreadPriority,
};
use std::cmp::Reverse;

/// One measured thread inside a pool's candidate set.
#[derive(Debug, Clone, Copy)]
pub struct Cand {
    pub tid: u32,
    /// Delta cycles since the previous loop.
    pub delta: u64,
    /// Already placed by THIS pool (keep-pass eligibility). Threads placed by
    /// earlier pools of the same process never reach this struct (design 3.2
    /// rule 1), so `placed` unambiguously means "ours".
    pub placed: bool,
    /// Placed in tier 2 AND sampled in a runnable scheduler state (Ready /
    /// Running / Standby / DeferredReady) instead of Waiting. Why this
    /// exists: a tier-2 floater shares cores with the pool's BOOSTED tier-1
    /// threads at its original priority, so on saturated cores its measured
    /// delta collapses purely because of its own placement. Comparing that
    /// corrupted delta against keep_min ejects the floater, the demote frees
    /// it, it measures hot again next loop, gets re-promoted... a 1-loop
    /// promote/demote oscillation (observed live: ratio=2.7 on 2 cores with
    /// 5x100% threads thrashed every single loop, even at keep=0.02). The
    /// scheduler state is the only available signal that separates
    /// placement-induced starvation (Ready) from genuine idleness (Waiting),
    /// so the keep-pass trusts it for tier-2 placed threads. Tier-1 threads
    /// cannot starve this way (boosted, at most k per core), so their
    /// below-keep delta stays authoritative.
    pub starved: bool,
}

/// Builds one pool's candidate set: live measured threads matching the on=
/// module-prefix filter (empty = any), minus threads placed by other pools.
///
/// `placed_pool` maps tid -> placing pool index and must already fold in the
/// decisions made by earlier pools THIS loop, so a thread just selected by an
/// earlier pool is excluded here even before any pin is applied. The module
/// string is the lowercased "name.dll+0xOFFSET" form from
/// resolve_address_to_module; prefix matching works because the module name
/// always comes first.
pub fn build_candidates(
    measured: &[(u32, u64, String)],
    placed_pool: &HashMap<u32, usize>,
    pool_idx: usize,
    on: &[(String, Option<ThreadPriority>)],
    starved: &HashSet<u32>,
) -> Vec<Cand> {
    measured
        .iter()
        .filter_map(|&(tid, delta, ref module)| {
            match placed_pool.get(&tid) {
                // Placed by an earlier pool: invisible. Placed by THIS pool:
                // stays a candidate so the keep-pass can retain it.
                Some(&p) if p != pool_idx => return None,
                _ => {}
            }
            if !on.is_empty() && !on.iter().any(|(prefix, _)| module.starts_with(prefix.as_str())) {
                return None;
            }
            Some(Cand {
                tid,
                delta,
                placed: placed_pool.contains_key(&tid),
                starved: starved.contains(&tid),
            })
        })
        .collect()
}

/// The first on= item matching a module string. Its `!prio` (if any)
/// overrides the pool's own prio policy for tier 1 (design 3: "!prio wins").
pub fn matched_on(on: &[(String, Option<ThreadPriority>)], module: &str) -> Option<Option<ThreadPriority>> {
    on.iter().find(|(prefix, _)| module.starts_with(prefix.as_str())).map(|(_, p)| *p)
}

/// Tier-1 priority target. Returns None when the policy says "do not touch".
/// `on_matched` is the matched_on result for the thread's module.
pub fn tier1_prio(pool: &Pool, on_matched: Option<Option<ThreadPriority>>, original: ThreadPriority) -> Option<ThreadPriority> {
    if let Some(Some(p)) = on_matched {
        return Some(p);
    }
    match pool.prio {
        PrioPolicy::Boost1 => Some(original.boost_one()),
        PrioPolicy::None => None,
        PrioPolicy::Explicit(p) => Some(p),
    }
}

/// Hysteresis streak update for ONE (pid, pool) candidate set.
///
/// v2 bug 1 was resetting streaks of ALL processes when one process showed
/// zero deltas; here the streak map is owned by a single (pid, pool) pair, so
/// an idle process (or pool) cannot disturb any other. Thresholds come from
/// the pool's EFFECTIVE hysteresis (per-pool override else global default),
/// so overrides govern both accumulation and selection.
pub fn update_streaks(streaks: &mut HashMap<u32, u8>, deltas: &[(u32, u64)], hyst: &Hysteresis) {
    let max = deltas.iter().map(|&(_, d)| d).max().unwrap_or(0);
    if max == 0 {
        streaks.values_mut().for_each(|s| *s = 0);
        return;
    }
    let entry_min = (max as f64 * hyst.entry) as u64;
    let keep_min = (max as f64 * hyst.keep) as u64;
    for &(tid, delta) in deltas {
        let streak = streaks.entry(tid).or_insert(0);
        if *streak > 0 {
            if delta < keep_min {
                *streak = 0;
            } else {
                *streak = (*streak + 1).min(254);
            }
        } else if delta >= entry_min {
            *streak = 1;
        }
    }
}

/// Top-n hysteresis selection, ranked by delta cycles descending.
///
/// Keep-pass first: threads already placed by this pool stay if they still
/// meet the keep threshold (prevents thrash on minor fluctuations). Then the
/// promote-pass fills remaining slots with threads meeting the entry
/// threshold AND the minimum streak (blocks briefly-active threads).
/// Same algorithm as v2's select_top_threads_with_hysteresis.
pub fn select_top(cands: &mut [Cand], streaks: &HashMap<u32, u8>, slots: usize, hyst: &Hysteresis) -> Vec<u32> {
    cands.sort_unstable_by_key(|c| Reverse(c.delta));
    let max = cands.first().map_or(0, |c| c.delta);
    if max == 0 || slots == 0 {
        return Vec::new();
    }
    let entry_min = (max as f64 * hyst.entry) as u64;
    let keep_min = (max as f64 * hyst.keep) as u64;
    let mut chosen: Vec<u32> = Vec::with_capacity(slots);
    let mut chosen_set: HashSet<u32> = HashSet::default();

    for c in cands.iter() {
        if chosen.len() >= slots {
            break;
        }
        // The starved exemption: a tier-2-placed thread below keep_min whose
        // scheduler state says "runnable" is starved BY its placement, not
        // idle (see Cand::starved); demoting it would oscillate. It stays
        // sticky until it is sampled Waiting.
        if c.placed && (c.delta >= keep_min || c.starved) {
            chosen.push(c.tid);
            chosen_set.insert(c.tid);
        }
    }
    for c in cands.iter() {
        if chosen.len() >= slots {
            break;
        }
        // tid 0 is the system idle thread; it can never be a real candidate,
        // but the guard costs nothing and keeps parity with v2.
        if c.tid == 0 || chosen_set.contains(&c.tid) {
            continue;
        }
        if c.delta >= entry_min && streaks.get(&c.tid).copied().unwrap_or(0) >= hyst.streak {
            chosen.push(c.tid);
            chosen_set.insert(c.tid);
        }
    }
    chosen
}

/// Where a selected thread ends up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tier {
    /// Pinned to a dealt set of logical cpus (flat indices, sorted ascending).
    /// Sorted because applied_ids comes back from the OS in flat-index order
    /// and the actuator's zero-syscall keep-pass compares desired == applied
    /// by vector equality.
    Tier1(Vec<u32>),
    /// Floats over the pool's full free core set at original priority.
    Tier2,
}

/// A physical core the pool may use this loop, with its (possibly
/// affinity-mask-filtered) logical indices.
#[derive(Debug, Clone)]
pub struct FreeCore {
    pub core_idx: usize,
    pub logicals: Vec<u32>,
}

/// The pool's DEAL SEQUENCE (design 3.1): all free cores' first SMT siblings
/// in pool order, then all second siblings, and so on (HT off: just the cores
/// in order). Dealing `span` consecutive slots from this transposed ring is
/// what lands a span-2 thread on two DIFFERENT physical cores whenever the
/// ring allows - full-core capacity, not two hyperthreads of one core.
fn deal_ring(free: &[FreeCore]) -> Vec<u32> {
    let depth = free.iter().map(|c| c.logicals.len()).max().unwrap_or(0);
    let mut ring = Vec::new();
    for level in 0..depth {
        for core in free {
            if let Some(&l) = core.logicals.get(level) {
                ring.push(l);
            }
        }
    }
    ring
}

/// Two-tier placement (design 3.1 + the 3.2 runtime starvation ruling).
///
/// tier1 capacity = free_cores * floor(ratio); everything beyond floats as
/// tier 2. This one rule covers both fractional-ratio overflow (design's 2.7
/// example) and ledger starvation (fewer free cores than declared), per
/// 3.2's "uniform overflow rule".
///
/// TIER MEMBERSHIP IS DEBOUNCED: a tier-1 incumbent (key of `current`) that
/// is still selected KEEPS tier 1 regardless of this loop's rank, and only a
/// fully unselected incumbent frees its slot for the top-ranked challenger.
/// Without this, threads whose workload rotates rank (game worker pools
/// alternating roles) swap pin+boost / float+restore across the
/// [C*floor(ratio)] boundary every single loop - observed live on cs2's
/// tier0.dll workers churning every 16s. Selection hysteresis alone cannot
/// stop it because BOTH boundary threads stay selected; the tier assignment
/// needs its own keep preference, mirroring the selection keep-pass one
/// level down.
///
/// Tier-1 slots come from the DEAL RING minus the slots held by kept
/// incumbents (skipping them is what prevents double-booking a single free
/// slot while another sits idle after a rank change): the j-th new
/// assignment takes `span` slots at ring position j*span, modular - demand
/// beyond the ring wraps and shares (ratio > 1, or n * span > ring length -
/// the design's own reference vectors do exactly this), and a ring shrunk
/// below `span` by ledger/mask filtering dedupes to what is left. Rationale
/// (3.1): cores in one pool are same-cluster, same-class by construction, so
/// balancing adds nothing.
///
/// Placements are STICKY: a still-selected thread keeps its current slot set
/// while every slot of it is still free, i.e. still part of this loop's ring
/// (a core lost to the ledger or the affinity mask forces a re-deal). Rank
/// changes alone never repin, which is what makes the keep-pass zero-syscall
/// at the actuator.
pub fn place(selected: &[u32], ratio: f64, span: usize, free: &[FreeCore], current: &HashMap<u32, Vec<u32>>) -> Vec<(u32, Tier)> {
    // ratio >= 1.0 and span >= 1 are enforced by the parser; the max(1)
    // guards keep hand-built Pools (unit tests) from degenerate rings.
    let k = (ratio.floor() as usize).max(1);
    let span = span.max(1);
    let cap = free.len() * k;
    let t1 = selected.len().min(cap);
    let mut out = Vec::with_capacity(selected.len());
    let ring = deal_ring(free);
    if ring.is_empty() {
        // No free slots: everything floats on an empty set, which the caller
        // treats as "pool does nothing" (starved) before ever reaching here.
        return selected.iter().map(|&tid| (tid, Tier::Tier2)).collect();
    }
    let in_ring: HashSet<u32> = ring.iter().copied().collect();

    // Tier-1 keep preference (the boundary debounce): incumbents first, in
    // this loop's rank order, then the top-ranked challengers for any slots
    // freed by unselected incumbents.
    let mut tier1: Vec<u32> = selected.iter().copied().filter(|tid| current.contains_key(tid)).take(t1).collect();
    if tier1.len() < t1 {
        tier1.extend(
            selected
                .iter()
                .copied()
                .filter(|tid| !current.contains_key(tid))
                .take(t1 - tier1.len()),
        );
    }
    let tier1_set: HashSet<u32> = tier1.iter().copied().collect();

    let mut kept: HashSet<u32> = HashSet::default();
    let mut kept_slots: HashSet<u32> = HashSet::default();
    for &tid in &tier1 {
        if let Some(set) = current.get(&tid)
            && set.iter().all(|s| in_ring.contains(s))
        {
            kept.insert(tid);
            kept_slots.extend(set.iter().copied());
            out.push((tid, Tier::Tier1(set.clone())));
        }
    }
    // The deal walks the ring modulo its length, skipping incumbent slots.
    // With no incumbents this is exactly the reference-vector ring walk.
    let avail: Vec<u32> = ring.iter().copied().filter(|s| !kept_slots.contains(s)).collect();
    let mut j = 0usize;
    for &tid in &tier1 {
        if kept.contains(&tid) {
            continue;
        }
        if avail.is_empty() {
            // Incumbents consumed the whole ring: nothing to deal, float
            // instead of double-booking a kept slot.
            out.push((tid, Tier::Tier2));
            continue;
        }
        let mut set: Vec<u32> = Vec::with_capacity(span.min(avail.len()));
        for i in 0..span {
            let slot = avail[(j * span + i) % avail.len()];
            if !set.contains(&slot) {
                set.push(slot);
            }
        }
        set.sort_unstable();
        j += 1;
        out.push((tid, Tier::Tier1(set)));
    }
    for &tid in selected {
        if !tier1_set.contains(&tid) {
            out.push((tid, Tier::Tier2));
        }
    }
    out
}

/// Threads that were placed last loop but are not selected this loop lose
/// their pin (design 3.1 rule 3). Dead threads are excluded: their handles
/// are already gone, so there is nothing to restore through them.
pub fn demote_diff(placed: &HashMap<u32, usize>, selected: &HashSet<u32>, live: &HashSet<u32>) -> Vec<u32> {
    let mut out: Vec<u32> = placed
        .iter()
        .filter_map(|(&tid, _)| {
            if live.contains(&tid) && !selected.contains(&tid) {
                Some(tid)
            } else {
                None
            }
        })
        .collect();
    out.sort_unstable();
    out
}

/// n for a pool: explicit override else floor(C * ratio) over the DECLARED
/// core count (design 3.1). Ledger starvation must not shrink n - shrinking
/// is expressed through tier-1 capacity so the excess still floats as tier 2
/// instead of vanishing from the selection.
pub fn pool_n(pool: &Pool, declared_core_count: usize) -> usize {
    pool.n.unwrap_or((declared_core_count as f64 * pool.ratio).floor() as usize)
}

/// Physical cores a pool claims in the global core ledger: exactly its
/// tier-1 footprint (design 3.1: any core contributing >= 1 slot to the
/// pool's tier-1 placements is claimed by that pool). The deal ring touches
/// one slot per core before revisiting any, so t1 tier-1 threads x `span`
/// slots occupy min(C, t1 * span) distinct cores, with C = declared core
/// count.
///
/// Claiming the whole DECLARED set instead (the original implementation)
/// starved every later pool overlapping it: the design's own game.exe
/// example (three pools on `pcores`, 3.2 rule 2) only works when an n=1
/// exclusive pool reserves ONE core and leaves the rest, so "cores taken by
/// a pool" means this footprint, nothing more. Tier-2 floaters claim
/// nothing: they share the tier-1 cores by construction.
pub fn tier1_cores_needed(pool: &Pool, declared_core_count: usize) -> usize {
    // Parser enforces ratio >= 1.0 and span >= 1; the max(1) guards keep
    // hand-built Pools (unit tests) well-defined.
    let k = (pool.ratio.floor() as usize).max(1);
    let t1 = pool_n(pool, declared_core_count).min(declared_core_count * k);
    declared_core_count.min(t1 * pool.span.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLOBAL: Hysteresis = Hysteresis {
        entry: 0.42,
        keep: 0.69,
        streak: 2,
    };

    fn cand(tid: u32, delta: u64, placed: bool) -> Cand {
        Cand {
            tid,
            delta,
            placed,
            starved: false,
        }
    }

    fn free_cores(n: usize) -> Vec<FreeCore> {
        (0..n)
            .map(|i| FreeCore {
                core_idx: i,
                logicals: vec![i as u32],
            })
            .collect()
    }

    // ---- hysteresis enter/keep/drop boundaries ----

    #[test]
    fn entry_boundary_exact_threshold_enters() {
        // max = 100, entry 0.42 -> entry_min = 42. Streak pre-warmed to 2.
        let mut streaks = HashMap::default();
        streaks.insert(1u32, 2u8);
        streaks.insert(2u32, 2u8);
        let mut cands = vec![cand(1, 100, false), cand(2, 42, false), cand(3, 41, false)];
        streaks.insert(3, 2);
        let sel = select_top(&mut cands, &streaks, 3, &GLOBAL);
        // 42 >= entry_min enters, 41 < entry_min does not.
        assert_eq!(sel, vec![1, 2]);
    }

    #[test]
    fn keep_pass_retains_placed_below_entry_but_above_keep() {
        // max = 100, keep_min = 69. Thread 2 is placed with delta 70: below
        // nothing here, so use 70 vs entry-checking newcomers with streak.
        let mut streaks = HashMap::default();
        streaks.insert(3u32, 5u8);
        let mut cands = vec![cand(1, 100, false), cand(2, 70, true), cand(3, 90, false)];
        // slots = 2: keep-pass takes tid 2 (placed, 70 >= 69); promote-pass
        // then fills with the highest eligible newcomer (tid 1 or 3).
        let sel = select_top(&mut cands, &streaks, 2, &GLOBAL);
        assert!(sel.contains(&2));
        assert_eq!(sel.len(), 2);
        // The other slot goes to tid 1 (delta 100, ranked first) which needs
        // streak: it has none, so it fails; tid 3 (streak 5, delta 90) enters.
        assert!(sel.contains(&3));
        assert!(!sel.contains(&1));
    }

    #[test]
    fn placed_thread_below_keep_drops() {
        // max = 100, keep_min = 69: the placed thread's delta 68 is below
        // keep. The drop is guaranteed by the COMPOSITION of update_streaks
        // and select_top on the same deltas: update_streaks zeroes the
        // streak of any thread below keep_min, so the keep-pass rejects it
        // (68 < 69) and the promote-pass cannot re-admit it either
        // (streak 0 < required 2), even though 68 >= entry_min. select_top
        // deliberately has no keep check in its promote-pass - it relies on
        // this invariant, which this test pins down end to end.
        let mut streaks = HashMap::default();
        streaks.insert(1u32, 5u8);
        streaks.insert(2u32, 5u8);
        update_streaks(&mut streaks, &[(1u32, 100u64), (2, 68)], &GLOBAL);
        assert_eq!(streaks[&2], 0);
        let mut cands = vec![cand(1, 100, false), cand(2, 68, true)];
        let sel = select_top(&mut cands, &streaks, 2, &GLOBAL);
        assert_eq!(sel, vec![1]);
    }

    #[test]
    fn keep_boundary_exact_threshold_survives() {
        // max = 100, keep_min = 69: a placed thread at exactly 69 keeps its
        // slot through the keep-pass without needing any streak.
        let streaks = HashMap::default();
        let mut cands = vec![cand(1, 100, false), cand(2, 69, true)];
        let sel = select_top(&mut cands, &streaks, 2, &GLOBAL);
        assert_eq!(sel, vec![2]);
    }

    #[test]
    fn promote_requires_streak() {
        let streaks = HashMap::default();
        let mut cands = vec![cand(1, 100, false)];
        // No streak -> no promotion despite delta >= entry.
        assert!(select_top(&mut cands, &streaks, 1, &GLOBAL).is_empty());
    }

    // ---- streak update + per-pid scoping ----

    #[test]
    fn streak_accumulates_and_resets_below_keep() {
        let mut streaks: HashMap<u32, u8> = HashMap::default();
        let deltas = [(1u32, 100u64), (2, 80)];
        // max=100, entry_min=42, keep_min=69.
        update_streaks(&mut streaks, &deltas, &GLOBAL);
        assert_eq!(streaks[&1], 1);
        assert_eq!(streaks[&2], 1);
        update_streaks(&mut streaks, &deltas, &GLOBAL);
        assert_eq!(streaks[&1], 2);
        assert_eq!(streaks[&2], 2);
        // tid 2 drops to 50: above entry but below keep -> streak resets.
        update_streaks(&mut streaks, &[(1, 100), (2, 50)], &GLOBAL);
        assert_eq!(streaks[&1], 3);
        assert_eq!(streaks[&2], 0);
    }

    #[test]
    fn zero_delta_reset_is_scoped_to_its_own_map() {
        // v2 bug 1: one idle process reset every process's streaks. Each
        // (pid, pool) owns its map, so pid A going idle leaves pid B intact.
        let mut pid_a: HashMap<u32, u8> = HashMap::default();
        let mut pid_b: HashMap<u32, u8> = HashMap::default();
        pid_a.insert(1, 3);
        pid_b.insert(1, 3);
        update_streaks(&mut pid_a, &[(1, 0)], &GLOBAL);
        assert_eq!(pid_a[&1], 0);
        assert_eq!(pid_b[&1], 3);
    }

    // ---- per-pool override vs global default ----

    #[test]
    fn per_pool_override_governs_streak_accumulation() {
        // Overrides feed update_streaks too, not just select_top: with entry
        // 0.90 a delta of 50 (max 100) never starts a streak, while the
        // global default (0.42) would have.
        let tough = Hysteresis {
            entry: 0.90,
            keep: 0.69,
            streak: 2,
        };
        let deltas = [(1u32, 100u64), (2, 50)];
        let mut streaks: HashMap<u32, u8> = HashMap::default();
        update_streaks(&mut streaks, &deltas, &tough);
        assert_eq!(streaks[&2], 0);
        update_streaks(&mut streaks, &deltas, &GLOBAL);
        assert_eq!(streaks[&2], 1);
    }

    #[test]
    fn per_pool_hyst_override_wins_over_global() {
        // Override entry 0.90: with max=100 a delta of 50 no longer enters,
        // although the global default (0.42) would admit it.
        let tough = Hysteresis {
            entry: 0.90,
            keep: 0.69,
            streak: 2,
        };
        let mut streaks = HashMap::default();
        streaks.insert(1u32, 10u8);
        streaks.insert(2u32, 10u8);
        let mut cands = vec![cand(1, 100, false), cand(2, 50, false)];
        let sel = select_top(&mut cands, &streaks, 2, &tough);
        assert_eq!(sel, vec![1]);
        // Same input under the global default admits both.
        let mut cands2 = vec![cand(1, 100, false), cand(2, 50, false)];
        let sel2 = select_top(&mut cands2, &streaks, 2, &GLOBAL);
        assert_eq!(sel2, vec![1, 2]);
    }

    // ---- placement shapes ----

    #[test]
    fn ratio_1_pins_one_thread_per_core() {
        let free = free_cores(3);
        let selected = vec![10, 11, 12];
        let placed = place(&selected, 1.0, 1, &free, &HashMap::default());
        // k=1, cap=3: all tier 1, round-robin one per core, no floaters.
        assert_eq!(
            placed,
            vec![(10, Tier::Tier1(vec![0])), (11, Tier::Tier1(vec![1])), (12, Tier::Tier1(vec![2]))]
        );
    }

    #[test]
    fn ratio_2_places_two_per_core() {
        let free = free_cores(2);
        let selected = vec![10, 11, 12, 13];
        let placed = place(&selected, 2.0, 1, &free, &HashMap::default());
        assert_eq!(
            placed,
            vec![
                (10, Tier::Tier1(vec![0])),
                (11, Tier::Tier1(vec![1])),
                (12, Tier::Tier1(vec![0])),
                (13, Tier::Tier1(vec![1])),
            ]
        );
    }

    #[test]
    fn ratio_2_7_with_two_cores_is_four_hard_plus_one_float() {
        // Design 3.1 worked example: C=2, ratio=2.7 -> k=2, n=floor(5.4)=5.
        let free = free_cores(2);
        let pool = Pool {
            on: Vec::new(),
            cpus: vec![0, 1],
            ratio: 2.7,
            n: None,
            span: 1,
            prio: PrioPolicy::Boost1,
            hyst: None,
        };
        assert_eq!(pool_n(&pool, 2), 5);
        let selected = vec![10, 11, 12, 13, 14];
        let placed = place(&selected, 2.7, 1, &free, &HashMap::default());
        assert_eq!(placed.len(), 5);
        let hard: Vec<_> = placed.iter().filter(|(_, t)| matches!(t, Tier::Tier1(_))).collect();
        assert_eq!(hard.len(), 4);
        assert_eq!(placed[4], (14, Tier::Tier2));
    }

    #[test]
    fn n_override_smaller_than_capacity_limits_selection() {
        // C=4, ratio=2 -> capacity 8, but n=1 pins a single exclusive thread.
        let pool = Pool {
            on: Vec::new(),
            cpus: vec![0, 1, 2, 3],
            ratio: 2.0,
            n: Some(1),
            span: 1,
            prio: PrioPolicy::Boost1,
            hyst: None,
        };
        assert_eq!(pool_n(&pool, 4), 1);
        let selected = vec![10];
        let placed = place(&selected, 2.0, 1, &free_cores(4), &HashMap::default());
        assert_eq!(placed, vec![(10, Tier::Tier1(vec![0]))]);
    }

    #[test]
    fn n_override_larger_than_capacity_overflows_to_float() {
        // C=2, ratio=1 (k=1, capacity 2), n=4: two hard pins + two floaters.
        let pool = Pool {
            on: Vec::new(),
            cpus: vec![0, 1],
            ratio: 1.0,
            n: Some(4),
            span: 1,
            prio: PrioPolicy::Boost1,
            hyst: None,
        };
        assert_eq!(pool_n(&pool, 2), 4);
        let selected = vec![10, 11, 12, 13];
        let placed = place(&selected, 1.0, 1, &free_cores(2), &HashMap::default());
        assert_eq!(placed[0], (10, Tier::Tier1(vec![0])));
        assert_eq!(placed[1], (11, Tier::Tier1(vec![1])));
        assert_eq!(placed[2], (12, Tier::Tier2));
        assert_eq!(placed[3], (13, Tier::Tier2));
    }

    #[test]
    fn existing_valid_placement_is_kept() {
        let free = free_cores(2);
        let mut current = HashMap::default();
        current.insert(11u32, vec![1]);
        let selected = vec![10, 11];
        let placed = place(&selected, 1.0, 1, &free, &current);
        // tid 11 keeps its slot [1]; tid 10 is dealt the next free slot (0).
        assert_eq!(placed, vec![(11, Tier::Tier1(vec![1])), (10, Tier::Tier1(vec![0]))]);
    }

    #[test]
    fn starvation_shrinks_tier1_and_overflows_uniformly() {
        // Declared 4 cores (n = 4 at ratio 1), but the ledger left only 2
        // free: capacity shrinks to 2, the other two selected threads float
        // exactly like fractional-ratio tier 2.
        let selected = vec![10, 11, 12, 13];
        let placed = place(&selected, 1.0, 1, &free_cores(2), &HashMap::default());
        assert_eq!(placed[0], (10, Tier::Tier1(vec![0])));
        assert_eq!(placed[1], (11, Tier::Tier1(vec![1])));
        assert_eq!(placed[2], (12, Tier::Tier2));
        assert_eq!(placed[3], (13, Tier::Tier2));
    }

    #[test]
    fn placement_on_core_ids_not_positions() {
        // Free cores carry topology logical indices; dealt slots must name
        // those indices, not positions in the free list.
        let free = vec![
            FreeCore {
                core_idx: 7,
                logicals: vec![14],
            },
            FreeCore {
                core_idx: 9,
                logicals: vec![18],
            },
        ];
        let placed = place(&[10, 11], 1.0, 1, &free, &HashMap::default());
        assert_eq!(placed, vec![(10, Tier::Tier1(vec![14])), (11, Tier::Tier1(vec![18]))]);
    }

    // ---- span / deal ring (design 3.1 reference vectors, verbatim) ----

    #[test]
    fn span_2_ht_off_reference_vector() {
        // HT off, pool cores (5)(6)(7), span=2: the ring is [5,6,7], so the
        // windows are 5;6 / 7;5 / 6;7 (sets are stored sorted).
        let free = vec![
            FreeCore {
                core_idx: 0,
                logicals: vec![5],
            },
            FreeCore {
                core_idx: 1,
                logicals: vec![6],
            },
            FreeCore {
                core_idx: 2,
                logicals: vec![7],
            },
        ];
        let placed = place(&[10, 11, 12], 1.0, 2, &free, &HashMap::default());
        assert_eq!(
            placed,
            vec![
                (10, Tier::Tier1(vec![5, 6])),
                (11, Tier::Tier1(vec![5, 7])),
                (12, Tier::Tier1(vec![6, 7])),
            ]
        );
    }

    #[test]
    fn span_2_ht_on_reference_vector() {
        // HT on, physical cores (5,6)(7,8)(9,10), span=2: the transposed ring
        // is [5,7,9,6,8,10] (all smt0 first), so a span-2 thread lands on two
        // DIFFERENT physical cores whenever the ring allows.
        let free = vec![
            FreeCore {
                core_idx: 0,
                logicals: vec![5, 6],
            },
            FreeCore {
                core_idx: 1,
                logicals: vec![7, 8],
            },
            FreeCore {
                core_idx: 2,
                logicals: vec![9, 10],
            },
        ];
        let placed = place(&[10, 11, 12], 1.0, 2, &free, &HashMap::default());
        assert_eq!(
            placed,
            vec![
                (10, Tier::Tier1(vec![5, 7])),
                (11, Tier::Tier1(vec![6, 9])),
                (12, Tier::Tier1(vec![8, 10])),
            ]
        );
    }

    #[test]
    fn span_1_ht_on_deals_distinct_cores_first() {
        // Same HT-on ring, span=1: smt0 of each core is dealt before any smt1.
        let free = vec![
            FreeCore {
                core_idx: 0,
                logicals: vec![5, 6],
            },
            FreeCore {
                core_idx: 1,
                logicals: vec![7, 8],
            },
        ];
        let placed = place(&[10, 11, 12, 13], 2.0, 1, &free, &HashMap::default());
        assert_eq!(
            placed,
            vec![
                (10, Tier::Tier1(vec![5])),
                (11, Tier::Tier1(vec![7])),
                (12, Tier::Tier1(vec![6])),
                (13, Tier::Tier1(vec![8])),
            ]
        );
    }

    #[test]
    fn span_wider_than_ring_dedupes() {
        // span=3 on a 2-slot ring: the wrap revisits a slot, deduped away.
        let free = free_cores(2);
        let placed = place(&[10], 1.0, 3, &free, &HashMap::default());
        assert_eq!(placed, vec![(10, Tier::Tier1(vec![0, 1]))]);
    }

    #[test]
    fn span_placements_are_sticky_across_rank_swaps() {
        // Both threads stay selected but their cycle ranking swaps: kept sets
        // must not move (zero-syscall keep-pass depends on it).
        let free = free_cores(2);
        let mut current = HashMap::default();
        current.insert(10u32, vec![0]);
        current.insert(11u32, vec![1]);
        let placed = place(&[11, 10], 1.0, 1, &free, &current);
        assert_eq!(placed, vec![(11, Tier::Tier1(vec![1])), (10, Tier::Tier1(vec![0]))]);
    }

    #[test]
    fn kept_thread_losing_a_slot_is_redealt() {
        // tid 11's old set [1, 99] has a slot no longer free: full re-deal
        // from the ring instead of a partial patch.
        let free = free_cores(3);
        let mut current = HashMap::default();
        current.insert(11u32, vec![1, 99]);
        let placed = place(&[10, 11], 1.0, 2, &free, &current);
        // Incumbents deal before challengers (debounce order): 11 takes ring
        // positions 0..2 -> [0,1], challenger 10 gets [2,0] -> [0,2].
        assert_eq!(placed, vec![(11, Tier::Tier1(vec![0, 1])), (10, Tier::Tier1(vec![0, 2]))]);
    }

    // ---- tier boundary debounce (live cs2 churn) ----

    #[test]
    fn tier1_incumbents_keep_tier_across_boundary_rank_swaps() {
        // C=2, ratio=1.5 -> tier-1 capacity 2, selection size 3. The floater
        // outranks BOTH incumbents this loop: without the debounce it would
        // evict one (pin/boost <-> float/restore churn every loop, seen live
        // on cs2's tier0.dll workers). Incumbents must keep tier 1.
        let free = free_cores(2);
        let mut current = HashMap::default();
        current.insert(10u32, vec![0]);
        current.insert(11u32, vec![1]);
        let placed = place(&[12, 10, 11], 1.5, 1, &free, &current);
        assert_eq!(
            placed,
            vec![(10, Tier::Tier1(vec![0])), (11, Tier::Tier1(vec![1])), (12, Tier::Tier2)]
        );
    }

    #[test]
    fn tier1_slot_frees_only_when_incumbent_unselected() {
        // Incumbent 11 dropped out of the selection entirely: challenger 12
        // (top ranked) takes the freed tier-1 slot.
        let free = free_cores(2);
        let mut current = HashMap::default();
        current.insert(10u32, vec![0]);
        current.insert(11u32, vec![1]);
        let placed = place(&[12, 10], 1.5, 1, &free, &current);
        assert_eq!(placed, vec![(10, Tier::Tier1(vec![0])), (12, Tier::Tier1(vec![1]))]);
    }

    #[test]
    fn fresh_deal_never_double_books_a_kept_slot() {
        // Incumbent 11 kept slot [0] through a rank swap; the blind ring
        // cursor would deal newcomer 10 slot [0] too, leaving slot 1 idle.
        // The deal skips incumbent-held slots instead.
        let free = free_cores(2);
        let mut current = HashMap::default();
        current.insert(11u32, vec![0]);
        let placed = place(&[10, 11], 1.0, 1, &free, &current);
        assert_eq!(placed, vec![(11, Tier::Tier1(vec![0])), (10, Tier::Tier1(vec![1]))]);
    }

    // ---- demote diff ----

    #[test]
    fn demote_diff_drops_unselected_live_threads_only() {
        let mut placed = HashMap::default();
        placed.insert(1u32, 0usize);
        placed.insert(2, 0);
        placed.insert(3, 1);
        let mut selected = HashSet::default();
        selected.insert(2u32);
        let mut live = HashSet::default();
        live.insert(1u32);
        live.insert(2u32);
        // tid 3 is dead: excluded (nothing to restore through a dead handle).
        assert_eq!(demote_diff(&placed, &selected, &live), vec![1]);
    }

    // ---- candidate building / module filter / earlier-pool exclusion ----

    #[test]
    fn candidates_exclude_threads_placed_by_earlier_pools() {
        let measured = vec![
            (1u32, 100u64, "engine.dll+0x10".to_string()),
            (2, 90, "engine.dll+0x20".to_string()),
            (3, 80, "render.dll+0x30".to_string()),
        ];
        let mut placed_pool = HashMap::default();
        placed_pool.insert(1u32, 0usize); // pool 0 owns tid 1
        placed_pool.insert(2, 1); // pool 1 (this pool) owns tid 2
        // Pool 1 with no module filter: tid 1 invisible, tid 2 kept as candidate.
        let cands = build_candidates(&measured, &placed_pool, 1, &[], &HashSet::default());
        assert_eq!(cands.len(), 2);
        assert!(cands.iter().any(|c| c.tid == 2 && c.placed));
        assert!(cands.iter().any(|c| c.tid == 3 && !c.placed));
        assert!(!cands.iter().any(|c| c.tid == 1));
    }

    #[test]
    fn module_filter_prefix_matching() {
        let measured = vec![
            (1u32, 100u64, "engine.dll+0x10".to_string()),
            (2, 90, "engine2.dll+0x20".to_string()),
            (3, 80, "render.dll+0x30".to_string()),
        ];
        let on = vec![("engine".to_string(), None)];
        let cands = build_candidates(&measured, &HashMap::default(), 0, &on, &HashSet::default());
        // Prefix (not exact) match: engine.dll and engine2.dll both match.
        assert_eq!(cands.len(), 2);
        let on2 = vec![("render.dll".to_string(), None)];
        let cands2 = build_candidates(&measured, &HashMap::default(), 0, &on2, &HashSet::default());
        assert_eq!(cands2.len(), 1);
        assert_eq!(cands2[0].tid, 3);
    }

    // ---- tier2 starvation stickiness (regression: live promote/demote loop) ----

    #[test]
    fn starved_tier2_thread_survives_keep_pass() {
        // Live e2e finding (ratio=2.7, 2 cores, 5x100% threads): the floater
        // runs at original priority against boosted tier-1 sharers, so its
        // measured delta collapses to ~0 while pinned. Without the starved
        // exemption the keep-pass ejects it and it re-promotes next loop -
        // an endless 1-loop oscillation. max = 100, keep_min = 69: delta 1
        // is far below keep, yet the runnable scheduler state says
        // "starved, not idle", so the floater keeps its slot.
        let streaks = HashMap::default();
        let mut starved_floater = cand(2, 1, true);
        starved_floater.starved = true;
        let mut cands = vec![cand(1, 100, true), starved_floater];
        let sel = select_top(&mut cands, &streaks, 2, &GLOBAL);
        assert_eq!(sel, vec![1, 2]);
    }

    #[test]
    fn idle_placed_thread_still_drops() {
        // The exemption must not glue genuinely idle threads to their slots:
        // a placed thread below keep that is NOT runnable (sampled Waiting)
        // demotes exactly as before (v2 parity, design 3.1 rule 3).
        let streaks = HashMap::default();
        let mut cands = vec![cand(1, 100, true), cand(2, 1, true)];
        let sel = select_top(&mut cands, &streaks, 2, &GLOBAL);
        assert_eq!(sel, vec![1]);
    }

    #[test]
    fn tier1_cores_needed_is_the_placement_footprint() {
        let pool = |ratio: f64, n: Option<usize>| Pool {
            on: Vec::new(),
            cpus: Vec::new(),
            ratio,
            n,
            span: 1,
            prio: PrioPolicy::Boost1,
            hyst: None,
        };
        // Exclusive single thread on a wide pool: claims ONE core, not all
        // 12 - this is what makes the ordered carve-out of design 3.2 work.
        assert_eq!(tier1_cores_needed(&pool(1.0, Some(1)), 12), 1);
        assert_eq!(tier1_cores_needed(&pool(1.0, Some(2)), 12), 2);
        // ratio=2 on 2 cores, n=4: both cores.
        assert_eq!(tier1_cores_needed(&pool(2.0, Some(4)), 2), 2);
        // ratio=2.7 on 2 cores: tier 1 fills both cores; the floater claims
        // nothing extra (it shares the tier-1 cores).
        assert_eq!(tier1_cores_needed(&pool(2.7, None), 2), 2);
        // Default n over a full declared set claims every core.
        assert_eq!(tier1_cores_needed(&pool(1.0, None), 3), 3);
    }

    // ---- tier1 priority policy ----

    #[test]
    fn module_bang_prio_wins_over_pool_policy() {
        let pool = Pool {
            on: vec![("engine.dll".to_string(), Some(ThreadPriority::Highest))],
            cpus: vec![0],
            ratio: 1.0,
            n: None,
            span: 1,
            prio: PrioPolicy::Explicit(ThreadPriority::Lowest),
            hyst: None,
        };
        let m = matched_on(&pool.on, "engine.dll+0x55");
        assert_eq!(tier1_prio(&pool, m, ThreadPriority::Normal), Some(ThreadPriority::Highest));
    }

    #[test]
    fn prio_policies() {
        let mut pool = Pool {
            on: Vec::new(),
            cpus: vec![0],
            ratio: 1.0,
            n: None,
            span: 1,
            prio: PrioPolicy::Boost1,
            hyst: None,
        };
        assert_eq!(tier1_prio(&pool, None, ThreadPriority::Normal), Some(ThreadPriority::AboveNormal));
        pool.prio = PrioPolicy::None;
        assert_eq!(tier1_prio(&pool, None, ThreadPriority::Normal), None);
        pool.prio = PrioPolicy::Explicit(ThreadPriority::Highest);
        assert_eq!(tier1_prio(&pool, None, ThreadPriority::Normal), Some(ThreadPriority::Highest));
        // No module match -> pool policy applies.
        pool.on = vec![("zzz.dll".to_string(), Some(ThreadPriority::Idle))];
        let m = matched_on(&pool.on, "engine.dll+0x1");
        assert_eq!(m, None);
        assert_eq!(tier1_prio(&pool, m, ThreadPriority::Normal), Some(ThreadPriority::Highest));
    }
}
