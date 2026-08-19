//! Machine topology detection backing the v3 cpu-spec built-ins
//! (pcores / ecores / all) and the `-topology` info mode.
//!
//! All logical indices here are flat indices: positions in the
//! GetSystemCpuSetInformation enumeration exposed by winapi.rs. That space is
//! what existing cpuset conversions and v2 aliases already use, so building
//! the v3 built-ins in the same space keeps them drop-in compatible.

use crate::{collections::HashMap, config::format_cpu_indices, log, winapi::cpuset_group_and_indices};
use windows::Win32::System::SystemInformation::{
    GetLogicalProcessorInformationEx, RelationProcessorCore, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoreClass {
    P,
    E,
}

#[derive(Clone, Debug)]
pub struct PhysCore {
    /// Flat logical indices of this core's SMT siblings (1 without SMT).
    pub logical_indices: Vec<u32>,
    pub efficiency_class: u8,
    pub class: CoreClass,
    pub group: u16,
}

#[derive(Clone, Debug)]
pub struct Topology {
    pub logical_count: u32,
    pub groups: u16,
    pub cores: Vec<PhysCore>,
}

/// Detection output before class labels exist. P/E is a derived property of
/// the whole machine (highest class present = P), so it is assigned centrally
/// in finish() rather than while parsing relations.
struct RawCore {
    logical_indices: Vec<u32>,
    efficiency_class: u8,
    group: u16,
}

impl Topology {
    /// Never panics and never fails: any detection problem degrades to the
    /// per-logical fallback so built-ins are always well-defined.
    pub fn detect() -> Topology {
        let entries = cpuset_group_and_indices();
        if entries.is_empty() {
            // Without the flat enumeration there is no index space to join
            // onto; available_parallelism keeps the fallback displayable.
            let n = std::thread::available_parallelism().map_or(0, |n| n.get() as u32);
            return fallback(n, &[]);
        }
        let logical_count = entries.len() as u32;
        match detect_cores(&entries) {
            Some(raw) if !raw.is_empty() => finish(logical_count, &entries, raw),
            _ => fallback(logical_count, &entries),
        }
    }

    /// Flat logical indices of all P-core physical cores.
    pub fn pcores(&self) -> Vec<u32> {
        self.indices_of(CoreClass::P)
    }

    /// Flat logical indices of all E-core physical cores (empty on
    /// homogeneous machines, where everything is P).
    pub fn ecores(&self) -> Vec<u32> {
        self.indices_of(CoreClass::E)
    }

    /// Every flat logical index.
    pub fn all(&self) -> Vec<u32> {
        (0..self.logical_count).collect()
    }

    fn indices_of(&self, class: CoreClass) -> Vec<u32> {
        let mut v: Vec<u32> = self
            .cores
            .iter()
            .filter(|c| c.class == class)
            .flat_map(|c| c.logical_indices.iter().copied())
            .collect();
        v.sort_unstable();
        v
    }
}

/// Labels raw cores and packs the final Topology. Group ids are contiguous
/// from 0 on Windows, so max+1 is the group count.
fn finish(logical_count: u32, entries: &[(u16, u8)], raw: Vec<RawCore>) -> Topology {
    // Highest efficiency class present is P, everything below is E: on a
    // homogeneous machine all cores share one class, which must label as P
    // with an empty ecores set.
    let max_class = raw.iter().map(|c| c.efficiency_class).max().unwrap_or(0);
    let mut cores: Vec<PhysCore> = raw
        .into_iter()
        .map(|c| PhysCore {
            class: if c.efficiency_class == max_class {
                CoreClass::P
            } else {
                CoreClass::E
            },
            logical_indices: c.logical_indices,
            efficiency_class: c.efficiency_class,
            group: c.group,
        })
        .collect();
    // Sort by first sibling so the core-id table is stable across runs even
    // if the relation enumeration order ever changes.
    cores.sort_by_key(|c| c.logical_indices.first().copied().unwrap_or(u32::MAX));
    Topology {
        logical_count,
        groups: entries.iter().map(|&(g, _)| g).max().map_or(0, |m| m + 1),
        cores,
    }
}

/// Degraded shape used when the OS will not describe core relations: one
/// synthetic P core per logical cpu. This keeps all == pcores and ecores
/// empty, so configs built on the built-ins still behave sanely.
fn fallback(logical_count: u32, entries: &[(u16, u8)]) -> Topology {
    log!("topology: core relation detection unavailable, treating each logical cpu as its own P core");
    let raw = (0..logical_count)
        .map(|i| RawCore {
            logical_indices: vec![i],
            efficiency_class: 0,
            group: entries.get(i as usize).map_or(0, |&(g, _)| g),
        })
        .collect();
    finish(logical_count, entries, raw)
}

/// Parses RelationProcessorCore records into raw cores joined onto the flat
/// index space. Returns None when the API itself fails.
fn detect_cores(entries: &[(u16, u8)]) -> Option<Vec<RawCore>> {
    // (group, index-in-group) -> flat index: the join key between group
    // affinity masks and the cpuset enumeration positions.
    let flat_of: HashMap<(u16, u8), u32> = entries.iter().enumerate().map(|(flat, &key)| (key, flat as u32)).collect();

    let mut required: u32 = 0;
    // Expected to fail with ERROR_INSUFFICIENT_BUFFER; only the size matters.
    let _ = unsafe { GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut required) };
    if required == 0 {
        return None;
    }
    let mut buffer = vec![0u8; required as usize];
    unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            Some(buffer.as_mut_ptr() as *mut SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX),
            &mut required,
        )
        .ok()?;
    }

    let mut cores = Vec::new();
    let mut offset = 0usize;
    while offset < required as usize {
        let entry = unsafe { &*(buffer.as_ptr().add(offset) as *const SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX) };
        if entry.Size == 0 {
            break;
        }
        offset += entry.Size as usize;
        if entry.Relationship != RelationProcessorCore {
            continue;
        }
        let proc_rel = unsafe { &entry.Anonymous.Processor };
        // GroupMask is a flexible array (one GROUP_AFFINITY per group). A
        // physical core never spans groups, so each mask becomes one core
        // carrying that mask's group.
        for i in 0..proc_rel.GroupCount as usize {
            let mask = unsafe { *proc_rel.GroupMask.as_ptr().add(i) };
            let mut siblings: Vec<u32> = (0..usize::BITS as u8)
                .filter(|bit| mask.Mask & (1usize << bit) != 0)
                .filter_map(|bit| flat_of.get(&(mask.Group, bit)).copied())
                .collect();
            if siblings.is_empty() {
                continue;
            }
            siblings.sort_unstable();
            cores.push(RawCore {
                logical_indices: siblings,
                efficiency_class: proc_rel.EfficiencyClass,
                group: mask.Group,
            });
        }
    }
    Some(cores)
}

/// `-topology` mode output: the raw table plus the v3 built-ins in cpu-spec
/// syntax so they can be pasted into configs.
pub fn print_report() {
    let topo = Topology::detect();
    log!("=== CPU Topology ===");
    log!("logical cpus: {}", topo.logical_count);
    log!("processor groups: {}", topo.groups);
    log!("{:<5} {:<6} {:<16} {:<10} label", "core", "group", "logicals", "eff-class");
    for (id, core) in topo.cores.iter().enumerate() {
        log!(
            "{:<5} {:<6} {:<16} {:<10} {}",
            id,
            core.group,
            format_cpu_indices(&core.logical_indices),
            core.efficiency_class,
            match core.class {
                CoreClass::P => "P",
                CoreClass::E => "E",
            }
        );
    }
    // format_cpu_indices renders an empty set as "0" (v2 "don't modify"
    // semantics), which v3 would misread as cpu 0, so empties get a word.
    let fmt = |v: Vec<u32>| {
        if v.is_empty() {
            "(empty)".to_string()
        } else {
            format_cpu_indices(&v)
        }
    };
    log!("pcores = {}", fmt(topo.pcores()));
    log!("ecores = {}", fmt(topo.ecores()));
    log!("all = {}", fmt(topo.all()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(efficiency_class: u8, siblings: &[u32]) -> RawCore {
        RawCore {
            logical_indices: siblings.to_vec(),
            efficiency_class,
            group: 0,
        }
    }

    fn classes(t: &Topology) -> Vec<CoreClass> {
        t.cores.iter().map(|c| c.class).collect()
    }

    #[test]
    fn hybrid_max_class_is_p_rest_is_e() {
        let t = finish(6, &[(0, 0); 6], vec![raw(1, &[0, 1]), raw(1, &[2, 3]), raw(0, &[4]), raw(0, &[5])]);
        assert_eq!(classes(&t), vec![CoreClass::P, CoreClass::P, CoreClass::E, CoreClass::E]);
        assert_eq!(t.pcores(), vec![0, 1, 2, 3]);
        assert_eq!(t.ecores(), vec![4, 5]);
        assert_eq!(t.all(), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn homogeneous_machine_is_all_p() {
        let t = finish(4, &[(0, 0); 4], vec![raw(0, &[0]), raw(0, &[1]), raw(0, &[2]), raw(0, &[3])]);
        assert!(t.cores.iter().all(|c| c.class == CoreClass::P));
        assert!(t.ecores().is_empty());
        assert_eq!(t.pcores(), t.all());
    }

    #[test]
    fn three_tiers_only_the_top_is_p() {
        // e.g. a hypothetical chip with three efficiency classes: only the
        // highest counts as P, both lower tiers fold into E.
        let t = finish(6, &[(0, 0); 6], vec![raw(2, &[0]), raw(1, &[1]), raw(0, &[2, 3])]);
        assert_eq!(classes(&t), vec![CoreClass::P, CoreClass::E, CoreClass::E]);
        assert_eq!(t.pcores(), vec![0]);
        assert_eq!(t.ecores(), vec![1, 2, 3]);
    }

    #[test]
    fn cores_are_sorted_by_first_sibling() {
        let t = finish(4, &[(0, 0); 4], vec![raw(0, &[2, 3]), raw(0, &[0, 1])]);
        assert_eq!(t.cores[0].logical_indices, vec![0, 1]);
        assert_eq!(t.cores[1].logical_indices, vec![2, 3]);
    }

    #[test]
    fn fallback_makes_one_p_core_per_logical() {
        let entries: Vec<(u16, u8)> = (0..4).map(|i| (0, i)).collect();
        let t = fallback(4, &entries);
        assert_eq!(t.cores.len(), 4);
        assert!(t.cores.iter().enumerate().all(|(i, c)| c.logical_indices == vec![i as u32]));
        assert!(t.cores.iter().all(|c| c.class == CoreClass::P));
        assert_eq!(t.pcores(), t.all());
        assert!(t.ecores().is_empty());
        assert_eq!(t.groups, 1);
    }

    #[test]
    fn group_count_comes_from_entries() {
        let entries: Vec<(u16, u8)> = vec![(0, 0), (0, 1), (1, 0), (1, 1)];
        let t = fallback(4, &entries);
        assert_eq!(t.groups, 2);
    }
}
