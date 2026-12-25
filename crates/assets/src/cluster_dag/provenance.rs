//! Opt-in build trace for research; it is not a geometric certificate.
use std::ops::Range;

/// One successful group reduction. The outputs collectively replace the
/// inputs; no claim is made that one output corresponds to one input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DagReduction {
    pub(crate) inputs: Vec<u32>,
    pub(crate) outputs: Range<u32>,
}

impl DagReduction {
    /// Input cluster indices in this reduction.
    #[must_use]
    pub fn inputs(&self) -> &[u32] {
        &self.inputs
    }

    /// Contiguous range of output clusters collectively replacing the inputs.
    #[must_use]
    pub fn outputs(&self) -> Range<u32> {
        self.outputs.clone()
    }
}

/// Chronological successful reductions from level-zero meshlets.
///
/// This is valid only for the DAG returned by the same build. It does not
/// validate simplifier geometry, source triangle coverage, seams, skinning,
/// floating-point error, or GPU behaviour.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DagProvenance {
    pub(crate) leaves: Range<u32>,
    pub(crate) count: usize,
    pub(crate) reductions: Vec<DagReduction>,
}

impl DagProvenance {
    /// Reductions in build order.
    #[must_use]
    // qual:api — public diagnostic trace accessor or validator.
    pub fn reductions(&self) -> &[DagReduction] {
        &self.reductions
    }

    /// Original level-zero meshlet indices for this trace.
    #[must_use]
    pub fn leaves(&self) -> Range<u32> {
        self.leaves.clone()
    }

    /// Number of successful group reductions recorded.
    #[must_use]
    // qual:api — public diagnostic trace accessor or validator.
    pub fn reduction_count(&self) -> usize {
        self.reductions.len()
    }

    /// Verify a combinatorial frontier and return the reduction indices it
    /// uses, in reverse build order. It does not certify geometric coverage.
    #[must_use]
    pub fn frontier_reductions(&self, cut: &[u32]) -> Option<Vec<usize>> {
        if !self.valid_trace() {
            return None;
        }
        let mut live = vec![false; self.count];
        for &id in cut {
            let slot = live.get_mut(id as usize)?;
            if *slot {
                return None;
            }
            *slot = true;
        }
        let mut used = Vec::new();
        for (group_index, group) in self.reductions.iter().enumerate().rev() {
            let outputs = group.outputs.start as usize..group.outputs.end as usize;
            let selected = outputs.clone().filter(|&i| live[i]).count();
            if selected == 0 {
                continue;
            }
            if selected != outputs.len() || group.inputs.iter().any(|&i| live[i as usize]) {
                return None;
            }
            for index in outputs {
                live[index] = false;
            }
            for &index in &group.inputs {
                live[index as usize] = true;
            }
            used.push(group_index);
        }
        live.iter()
            .enumerate()
            .all(|(i, &present)| present == self.leaves.contains(&(i as u32)))
            .then_some(used)
    }

    /// Whether a cut expands to every recorded level-zero cluster exactly
    /// once. This is a combinatorial check, not a rendering certificate.
    #[must_use]
    // qual:api — public diagnostic trace accessor or validator.
    pub fn is_frontier(&self, cut: &[u32]) -> bool {
        self.frontier_reductions(cut).is_some()
    }

    fn valid_trace(&self) -> bool {
        if self.leaves.start != 0
            || self.leaves.end == 0
            || self.leaves.end as usize > self.count
            || self.count > u32::MAX as usize
        {
            return false;
        }
        let mut active = vec![false; self.count];
        active[..self.leaves.end as usize].fill(true);
        let mut next = self.leaves.end;
        for group in &self.reductions {
            if group.inputs.is_empty()
                || group.outputs.start != next
                || group.outputs.start >= group.outputs.end
                || group.outputs.end as usize > self.count
            {
                return false;
            }
            for &input in &group.inputs {
                let Some(slot) = active.get_mut(input as usize) else {
                    return false;
                };
                if !*slot {
                    return false;
                }
                *slot = false;
            }
            active[group.outputs.start as usize..group.outputs.end as usize].fill(true);
            next = group.outputs.end;
        }
        next as usize == self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn trace() -> DagProvenance {
        DagProvenance {
            leaves: 0..4,
            count: 8,
            reductions: vec![
                DagReduction {
                    inputs: vec![0, 1],
                    outputs: 4..6,
                },
                DagReduction {
                    inputs: vec![2, 4],
                    outputs: 6..8,
                },
            ],
        }
    }
    #[test]
    fn accepts_complete_rewrites_and_rejects_partial_or_duplicate_cuts() {
        let p = trace();
        assert!(p.is_frontier(&[0, 1, 2, 3]));
        assert!(p.is_frontier(&[2, 3, 4, 5]));
        assert!(p.is_frontier(&[3, 5, 6, 7]));
        assert_eq!(p.frontier_reductions(&[0, 1, 2, 3]), Some(vec![]));
        assert_eq!(p.frontier_reductions(&[3, 5, 6, 7]), Some(vec![1, 0]));
        for mask in 0_u32..(1 << 8) {
            let cut: Vec<_> = (0..8).filter(|i| mask & (1 << i) != 0).collect();
            let known = cut == [0, 1, 2, 3] || cut == [2, 3, 4, 5] || cut == [3, 5, 6, 7];
            assert_eq!(p.is_frontier(&cut), known, "mask={mask}");
        }
        for bad in [
            &[][..],
            &[0, 1, 2][..],
            &[2, 3, 4][..],
            &[3, 5, 6][..],
            &[0, 1, 2, 3, 4, 5][..],
            &[3, 5, 6, 7, 7][..],
            &[3, 5, 6, 99][..],
        ] {
            assert!(!p.is_frontier(bad), "{bad:?}");
        }
    }
    #[test]
    fn malformed_traces_fail_closed() {
        let mut p = trace();
        p.reductions[1].inputs.push(2);
        assert!(!p.is_frontier(&[0, 1, 2, 3]));
        let mut p = trace();
        p.reductions[1].outputs = 5..8;
        assert!(!p.is_frontier(&[0, 1, 2, 3]));
        let mut p = trace();
        p.reductions[1].inputs[0] = 99;
        assert!(!p.is_frontier(&[0, 1, 2, 3]));
        assert!(!DagProvenance::default().is_frontier(&[]));
    }
}
