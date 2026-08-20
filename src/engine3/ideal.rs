//! ideal+= actuation (DESIGN_V3.md 4): soft SetThreadIdealProcessorEx hints
//! for the hysteresis-selected top threads, one hint per listed cpu. Same
//! selection engine as pools (select.rs); this module holds the ideal-specific
//! decide/actuate halves.
//!
//! Why a separate mechanism from pools: a pool PIN is a hard scheduler
//! constraint (cpu sets), while an ideal hint only nudges the Windows
//! dispatcher's first choice - the right tool when the process may keep its
//! freedom but should prefer certain cores (e.g. inside a pool-pinned set).
//! Unlike v2's apply_ideal_processors, the mapping from flat cpu indices to
//! (group, number) goes through the cpu-set enumeration, so multi-group
//! systems no longer get everything steered into group 0 (v2 bug 4).

use crate::{
    apply::ApplyConfigResult,
    collections::{HashMap, HashSet},
    engine3::stats::{self, TidState},
    logging::Operation,
    winapi::{cpuset_group_and_indices, get_thread_ideal_processor_ex, set_thread_ideal_processor_ex},
};
use windows::Win32::Foundation::HANDLE;

/// One applied ideal hint: the cpu currently hinted and the OS ideal the
/// thread had at first touch (the demote restore target).
#[derive(Debug, Clone, Copy)]
pub struct IdealAssign {
    pub cur_flat: u32,
    pub prev_group: u16,
    pub prev_number: u8,
}

/// Pure decision: which (tid, flat cpu) hints to apply and which incumbents
/// to release. Incumbents still selected keep their exact cpu (sticky, like
/// pool placements), so a rank swap among selected threads causes zero
/// syscalls; freed cpus go to new selected threads in rule-cpus order.
/// `selected` is already capped to rule_cpus.len() by select_top.
pub fn decide_ideal(
    selected: &[u32],
    rule_cpus: &[u32],
    current: &HashMap<u32, IdealAssign>,
    live: &HashSet<u32>,
) -> (Vec<(u32, u32)>, Vec<u32>) {
    let selected_set: HashSet<u32> = selected.iter().copied().collect();
    let mut claimed: HashSet<u32> = HashSet::default();
    for &tid in selected {
        if let Some(a) = current.get(&tid)
            && rule_cpus.contains(&a.cur_flat)
        {
            claimed.insert(a.cur_flat);
        }
    }
    let free: Vec<u32> = rule_cpus.iter().copied().filter(|c| !claimed.contains(c)).collect();
    let mut assigns = Vec::new();
    let mut fi = 0usize;
    for &tid in selected {
        let kept = current.get(&tid).is_some_and(|a| rule_cpus.contains(&a.cur_flat));
        if !kept && fi < free.len() {
            assigns.push((tid, free[fi]));
            fi += 1;
        }
    }
    let mut releases: Vec<u32> = current
        .iter()
        .filter_map(|(&tid, _)| (live.contains(&tid) && !selected_set.contains(&tid)).then_some(tid))
        .collect();
    releases.sort_unstable();
    (assigns, releases)
}

/// flat index <-> (group, number) via the cpu-set enumeration (the same
/// index space every other v3 component uses, so aliases Just Work).
fn flat_to_gn(flat: u32) -> Option<(u16, u8)> {
    cpuset_group_and_indices().get(flat as usize).copied()
}

fn gn_to_flat(group: u16, number: u8) -> Option<u32> {
    cpuset_group_and_indices()
        .iter()
        .position(|&(g, n)| g == group && n == number)
        .map(|p| p as u32)
}

fn read_handle(ts: &TidState) -> Option<HANDLE> {
    let h = ts.handle.as_ref()?;
    Some(if h.r_handle.is_invalid() { h.r_limited_handle } else { h.r_handle })
}

fn write_handle(ts: &TidState) -> Option<HANDLE> {
    let h = ts.handle.as_ref()?;
    if !h.w_handle.is_invalid() {
        Some(h.w_handle)
    } else if !h.w_limited_handle.is_invalid() {
        Some(h.w_limited_handle)
    } else {
        None
    }
}

/// Executes one ideal rule's decision. `assigned` is this rule's persistent
/// tid -> IdealAssign map (taken out of PidState by the caller to satisfy the
/// borrow checker). Zero-syscall keep-pass: a thread whose applied hint still
/// matches the decision is never touched.
#[allow(clippy::too_many_arguments)]
pub fn apply_ideal(
    pid: u32,
    name: &str,
    rule_cpus: &[u32],
    assigns: &[(u32, u32)],
    releases: &[u32],
    assigned: &mut HashMap<u32, IdealAssign>,
    threads: &mut HashMap<u32, TidState>,
    dry_run: bool,
    result: &mut ApplyConfigResult,
) {
    for &(tid, flat) in assigns {
        if assigned.get(&tid).is_some_and(|a| a.cur_flat == flat) {
            continue;
        }
        let Some(ts) = threads.get_mut(&tid) else {
            continue;
        };
        let module = stats::module_of(pid, ts);
        let Some((group, number)) = flat_to_gn(flat) else {
            continue;
        };
        if dry_run {
            result.add_change(format!(
                "Thread {} -> (would assign ideal cpu {} (group {}), start={})",
                tid, flat, group, module
            ));
            continue;
        }
        // First touch: read the OS ideal as the demote restore target, and
        // claim in place when it already sits in this rule's free pool (v2's
        // lazy set - a matching hint is as good as an applied one, and no
        // syscall is needed). A failed read does not block assignment: prev
        // just defaults to the target, making the later restore a no-op.
        if !assigned.contains_key(&tid)
            && let Some(r_handle) = read_handle(ts)
            && let Ok(os_ideal) = get_thread_ideal_processor_ex(r_handle)
        {
            if let Some(os_flat) = gn_to_flat(os_ideal.Group, os_ideal.Number) {
                let claimed: HashSet<u32> = assigned.values().map(|a| a.cur_flat).collect();
                let os_free = rule_cpus.contains(&os_flat) && !claimed.contains(&os_flat);
                if os_free {
                    assigned.insert(
                        tid,
                        IdealAssign {
                            cur_flat: os_flat,
                            prev_group: os_ideal.Group,
                            prev_number: os_ideal.Number,
                        },
                    );
                    continue;
                }
            }
            let prev = (os_ideal.Group, os_ideal.Number);
            assign_one(pid, tid, name, flat, group, number, prev, assigned, ts, result, &module);
            continue;
        }
        // Re-assignment (thread moved between cpus by a later decision), or
        // the read failed: keep the stored prev when there is one.
        let prev = assigned.get(&tid).map(|a| (a.prev_group, a.prev_number)).unwrap_or((group, number));
        assign_one(pid, tid, name, flat, group, number, prev, assigned, ts, result, &module);
    }

    for &tid in releases {
        let Some(entry) = assigned.get(&tid).copied() else {
            continue;
        };
        let module = threads.get(&tid).map(|ts| stats::module_of(pid, ts)).unwrap_or_default();
        if dry_run {
            result.add_change(format!(
                "Thread {} -> (would restore ideal cpu {} (group {}), start={})",
                tid, entry.prev_number, entry.prev_group, module
            ));
            continue;
        }
        let Some(ts) = threads.get_mut(&tid) else {
            assigned.remove(&tid);
            continue;
        };
        let Some(w_handle) = write_handle(ts) else {
            assigned.remove(&tid);
            continue;
        };
        match set_thread_ideal_processor_ex(w_handle, entry.prev_group, entry.prev_number) {
            Ok(_) => {
                result.add_change(format!(
                    "Thread {} -> (restored ideal cpu {} (group {}), start={})",
                    tid, entry.prev_number, entry.prev_group, module
                ));
            }
            Err(_) => stats::log_win_error(pid, tid, name, "engine3 apply_ideal", Operation::SetThreadIdealProcessorEx, result),
        }
        // Drop the record even on failure: a persistent failure (access
        // rights) must not be retried every loop (v2 demote parity).
        assigned.remove(&tid);
    }
}

/// Applies one hint and records it. `prev` is the restore target captured by
/// the caller (OS ideal at first touch, or the target itself when unreadable
/// - which turns the eventual restore into a harmless no-op).
#[allow(clippy::too_many_arguments)]
fn assign_one(
    pid: u32,
    tid: u32,
    name: &str,
    flat: u32,
    group: u16,
    number: u8,
    prev: (u16, u8),
    assigned: &mut HashMap<u32, IdealAssign>,
    ts: &mut TidState,
    result: &mut ApplyConfigResult,
    module: &str,
) {
    let Some(w_handle) = write_handle(ts) else {
        return;
    };
    match set_thread_ideal_processor_ex(w_handle, group, number) {
        Ok(_) => {
            assigned.insert(
                tid,
                IdealAssign {
                    cur_flat: flat,
                    prev_group: prev.0,
                    prev_number: prev.1,
                },
            );
            result.add_change(format!(
                "Thread {} -> (ideal cpu {} (group {}), start={})",
                tid, flat, group, module
            ));
        }
        Err(_) => stats::log_win_error(pid, tid, name, "engine3 apply_ideal", Operation::SetThreadIdealProcessorEx, result),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assign(flat: u32) -> IdealAssign {
        IdealAssign {
            cur_flat: flat,
            prev_group: 0,
            prev_number: 99,
        }
    }

    fn live(tids: &[u32]) -> HashSet<u32> {
        tids.iter().copied().collect()
    }

    #[test]
    fn fresh_assignment_in_cpu_order() {
        let (assigns, releases) = decide_ideal(&[10, 11], &[5, 6], &HashMap::default(), &live(&[10, 11]));
        assert_eq!(assigns, vec![(10, 5), (11, 6)]);
        assert!(releases.is_empty());
    }

    #[test]
    fn rank_swap_among_selected_is_zero_syscall() {
        let mut current = HashMap::default();
        current.insert(10u32, assign(5));
        current.insert(11u32, assign(6));
        let (assigns, releases) = decide_ideal(&[11, 10], &[5, 6], &current, &live(&[10, 11]));
        assert!(assigns.is_empty());
        assert!(releases.is_empty());
    }

    #[test]
    fn dropped_incumbent_frees_its_cpu_and_is_released() {
        let mut current = HashMap::default();
        current.insert(10u32, assign(5));
        current.insert(11u32, assign(6));
        let (assigns, releases) = decide_ideal(&[11, 12], &[5, 6], &current, &live(&[10, 11, 12]));
        assert_eq!(assigns, vec![(12, 5)]);
        assert_eq!(releases, vec![10]);
    }

    #[test]
    fn dead_incumbent_is_not_released_through_a_dead_handle() {
        let mut current = HashMap::default();
        current.insert(10u32, assign(5));
        // tid 10 is gone from the live set: nothing to restore through.
        let (_, releases) = decide_ideal(&[], &[5], &current, &live(&[]));
        assert!(releases.is_empty());
    }

    #[test]
    fn incumbent_whose_cpu_left_the_rule_set_is_redealt() {
        let mut current = HashMap::default();
        current.insert(10u32, assign(9)); // 9 not in the rule any more
        let (assigns, _) = decide_ideal(&[10], &[5, 6], &current, &live(&[10]));
        assert_eq!(assigns, vec![(10, 5)]);
    }
}
