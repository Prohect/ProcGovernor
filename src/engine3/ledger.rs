//! Global core ledger (DESIGN_V3.md 3.2 rule 2): phys core -> owning
//! (pid, pool idx), claimed in declaration order across ALL processes, so
//! overlapping pool cpu sets are legal and resolve as ordered carve-out.
//!
//! The ledger is pure derived state (config rules x live pids x topology),
//! so it is rebuilt from scratch every loop instead of being maintained
//! incrementally: a process exit automatically frees its cores for later
//! pools, and config reload needs no special ledger handling.

use crate::{collections::HashMap, topology::Topology};

#[derive(Debug, Default)]
pub struct CoreLedger {
    /// Topology core index -> owning (pid, pool index within its rule).
    owner: HashMap<usize, (u32, usize)>,
}

impl CoreLedger {
    /// `claims` must be in declaration order: (pid, pool_idx, declared core
    /// indices). Earlier pools claim first; a core already owned is invisible
    /// to later pools.
    pub fn build(claims: &[(u32, usize, Vec<usize>)]) -> Self {
        let mut owner = HashMap::default();
        for &(pid, pool_idx, ref cores) in claims {
            for &core in cores {
                owner.entry(core).or_insert((pid, pool_idx));
            }
        }
        Self { owner }
    }

    /// The pool's eligible cores: its declared cores minus cores owned by
    /// OTHER (pid, pool) pairs. Its own claims stay eligible so re-deciding
    /// the same pool next loop is stable.
    pub fn free_cores(&self, declared: &[usize], pid: u32, pool_idx: usize) -> Vec<usize> {
        declared
            .iter()
            .copied()
            .filter(|core| match self.owner.get(core) {
                None => true,
                Some(&(p, i)) => p == pid && i == pool_idx,
            })
            .collect()
    }
}

/// Pool cpus (flat logical indices) -> topology core indices. A core belongs
/// to the pool when ANY of its logicals is listed: the allocation unit is the
/// physical core (design 3), so naming one sibling names the whole core.
pub fn cores_of_pool(topo: &Topology, cpus: &[u32]) -> Vec<usize> {
    topo.cores
        .iter()
        .enumerate()
        .filter_map(|(idx, core)| {
            if core.logical_indices.iter().any(|i| cpus.contains(i)) {
                Some(idx)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::topology::{CoreClass, PhysCore};

    fn topo(n_cores: usize) -> Topology {
        Topology {
            logical_count: n_cores as u32,
            groups: 1,
            cores: (0..n_cores)
                .map(|i| PhysCore {
                    logical_indices: vec![i as u32],
                    efficiency_class: 0,
                    class: CoreClass::P,
                    group: 0,
                })
                .collect(),
        }
    }

    #[test]
    fn declaration_order_claims_first() {
        // Two pools of one process overlap on cores {0,1,2}: the earlier pool
        // takes all three, the later one finds nothing.
        let ledger = CoreLedger::build(&[(100, 0, vec![0, 1, 2]), (100, 1, vec![0, 1, 2])]);
        assert_eq!(ledger.free_cores(&[0, 1, 2], 100, 0), vec![0, 1, 2]);
        assert!(ledger.free_cores(&[0, 1, 2], 100, 1).is_empty());
    }

    #[test]
    fn carve_out_across_processes() {
        // The ordered carve-out pattern: pid 100's exclusive pool takes core
        // 0, pid 200's pool spreads over the rest of the overlap.
        let ledger = CoreLedger::build(&[(100, 0, vec![0, 1]), (200, 0, vec![0, 1, 2, 3])]);
        assert_eq!(ledger.free_cores(&[0, 1], 100, 0), vec![0, 1]);
        assert_eq!(ledger.free_cores(&[0, 1, 2, 3], 200, 0), vec![2, 3]);
    }

    #[test]
    fn starvation_leaves_subset_for_later_pool() {
        // Declared {0,1,2,3}, cores 0,1 taken by an earlier pool of another
        // process -> later pool's eligible set is {2,3}; tier-1 capacity
        // shrink from there is select.rs's uniform overflow rule.
        let ledger = CoreLedger::build(&[(100, 0, vec![0, 1]), (200, 0, vec![0, 1, 2, 3])]);
        let free = ledger.free_cores(&[0, 1, 2, 3], 200, 0);
        assert_eq!(free, vec![2, 3]);
    }

    #[test]
    fn cores_of_pool_folds_logicals_to_cores() {
        let t = Topology {
            logical_count: 4,
            groups: 1,
            cores: vec![
                PhysCore {
                    logical_indices: vec![0, 1],
                    efficiency_class: 0,
                    class: CoreClass::P,
                    group: 0,
                },
                PhysCore {
                    logical_indices: vec![2, 3],
                    efficiency_class: 0,
                    class: CoreClass::P,
                    group: 0,
                },
            ],
        };
        // Naming one sibling names the whole physical core.
        assert_eq!(cores_of_pool(&t, &[0]), vec![0]);
        assert_eq!(cores_of_pool(&t, &[1, 2]), vec![0, 1]);
        assert!(cores_of_pool(&t, &[9]).is_empty());
        let _ = topo(1);
    }
}
