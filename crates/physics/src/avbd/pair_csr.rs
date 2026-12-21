//! Per-step body→contact-pair CSR index for the primal solve.
//!
//! [`AvbdEngine::solve_body`] visits every pair that names body `h` in
//! ascending pair order; a full scan per body makes the sweep O(n·pairs).
//! [`PairCsr`] is that same sequence grouped by body, built once per pair
//! topology (a step): the sweep becomes O(n + pairs) while the visit order
//! per body is unchanged, so results stay bit-identical.
//!
//! [`AvbdEngine::solve_body`]: super::AvbdEngine::solve_body

use super::AvbdPair;

/// Stable body→pair adjacency for one solve step.
///
/// `order` groups pair indices by endpoint and keeps them ascending within a
/// body: exactly the sequence `for pi in 0..pairs.len()` produced for that
/// body. A self-pair (both endpoints the same body) appears once, matching
/// the scan's single visit with `is_a` true. Endpoints outside the body
/// roster are dropped, matching a scan whose body index can never equal them.
#[derive(Clone, Debug)]
pub(super) struct PairCsr {
    /// Pair indices grouped by body, ascending within a body.
    order: Vec<usize>,
    /// Body-indexed `(start, count)` into `order`.
    ranges: Vec<(usize, usize)>,
    /// Set when the engine's pair list changed; [`Self::ensure`] rebuilds.
    dirty: bool,
}

impl Default for PairCsr {
    /// Dirty: a default instance has never seen the current pair list.
    fn default() -> Self {
        Self {
            order: Vec::new(),
            ranges: Vec::new(),
            dirty: true,
        }
    }
}

impl PairCsr {
    /// Invalidate after a pair-list mutation (push, remove, endpoint remap).
    pub(super) fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Rebuild the index if the pair list changed since the last build.
    pub(super) fn ensure(&mut self, body_count: usize, pairs: &[AvbdPair]) {
        if self.dirty {
            self.rebuild(body_count, pairs);
        }
    }

    /// `(start, count)` of `body`'s pairs among the [`Self::pair`] slots.
    pub(super) fn range(&self, body: usize) -> (usize, usize) {
        self.ranges.get(body).copied().unwrap_or((0, 0))
    }

    /// Pair index at one slot of a body's range.
    pub(super) fn pair(&self, slot: usize) -> usize {
        self.order[slot]
    }

    /// Counting-sort the current pair list by endpoint. Stable, so each
    /// body's slice stays in ascending pair order.
    fn rebuild(&mut self, body_count: usize, pairs: &[AvbdPair]) {
        self.ranges.clear();
        self.ranges.resize(body_count, (0, 0));
        for pair in pairs {
            self.count(pair.a);
            if pair.b != pair.a {
                self.count(pair.b);
            }
        }
        let mut total = 0;
        for range in &mut self.ranges {
            range.0 = total;
            total += range.1;
        }
        self.order.clear();
        self.order.resize(total, 0);
        // Reuse `count` as the write cursor while filling, then restore it.
        for range in &mut self.ranges {
            range.1 = range.0;
        }
        for (index, pair) in pairs.iter().enumerate() {
            self.write(pair.a, index);
            if pair.b != pair.a {
                self.write(pair.b, index);
            }
        }
        for range in &mut self.ranges {
            range.1 -= range.0;
        }
        self.dirty = false;
    }

    fn count(&mut self, endpoint: usize) {
        if let Some(range) = self.ranges.get_mut(endpoint) {
            range.1 += 1;
        }
    }

    fn write(&mut self, endpoint: usize, index: usize) {
        let Some(range) = self.ranges.get_mut(endpoint) else {
            return;
        };
        let slot = range.1;
        range.1 += 1;
        self.order[slot] = index;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn pair(a: usize, b: usize) -> AvbdPair {
        AvbdPair {
            a,
            b,
            n: Vec3::Y,
            mu: [0.0; 2],
            gap: 0.0,
            points: Vec::new(),
        }
    }

    fn sequence(csr: &PairCsr, body: usize) -> Vec<usize> {
        let (start, count) = csr.range(body);
        (start..start + count).map(|slot| csr.pair(slot)).collect()
    }

    fn scan(pairs: &[AvbdPair], body: usize) -> Vec<usize> {
        (0..pairs.len())
            .filter(|&pi| pairs[pi].a == body || pairs[pi].b == body)
            .collect()
    }

    #[test]
    fn csr_sequence_matches_the_scan_for_every_body() {
        let pairs = [
            pair(2, 0),
            pair(1, 1),
            pair(0, 2),
            pair(3, 0),
            pair(0, 4),
            pair(2, 3),
        ];
        let mut csr = PairCsr::default();
        csr.ensure(5, &pairs);
        for body in 0..5 {
            assert_eq!(sequence(&csr, body), scan(&pairs, body), "body {body}");
        }
        // Every incidence is covered exactly once: each pair once per
        // distinct endpoint (a self-pair once).
        let total: usize = (0..5).map(|b| csr.range(b).1).sum();
        assert_eq!(total, 2 * pairs.len() - 1);
    }

    #[test]
    fn self_pair_is_visited_once() {
        let pairs = [pair(1, 1)];
        let mut csr = PairCsr::default();
        csr.ensure(2, &pairs);
        assert_eq!(sequence(&csr, 1), [0]);
        assert_eq!(csr.range(0), (0, 0));
    }

    #[test]
    fn statics_get_ranges_and_keep_their_pairs() {
        // Static bodies stay in the roster; the index is type-blind, so the
        // dynamic partner still sees the pair (and vice versa).
        let pairs = [pair(0, 1)];
        let mut csr = PairCsr::default();
        csr.ensure(2, &pairs);
        assert_eq!(sequence(&csr, 0), [0]);
        assert_eq!(sequence(&csr, 1), [0]);
    }

    #[test]
    fn out_of_range_endpoints_are_dropped_without_panicking() {
        let pairs = [pair(0, 7), pair(7, 8)];
        let mut csr = PairCsr::default();
        csr.ensure(1, &pairs);
        assert_eq!(sequence(&csr, 0), [0]);
        assert_eq!(csr.range(0), (0, 1));
    }

    #[test]
    fn rebuild_after_invalidate_sees_new_pairs() {
        let mut pairs = vec![pair(0, 1)];
        let mut csr = PairCsr::default();
        csr.ensure(2, &pairs);
        pairs.push(pair(0, 1));
        // A stale index keeps the old sequence: `ensure` only rebuilds when
        // the engine invalidated it on mutation.
        csr.ensure(2, &pairs);
        assert_eq!(sequence(&csr, 0), [0]);
        csr.invalidate();
        csr.ensure(2, &pairs);
        assert_eq!(sequence(&csr, 0), [0, 1]);
        assert_eq!(sequence(&csr, 1), [0, 1]);
    }

    #[test]
    fn empty_pair_list_keeps_empty_body_ranges() {
        let mut csr = PairCsr::default();
        csr.ensure(3, &[]);
        for body in 0..3 {
            assert_eq!(csr.range(body), (0, 0));
        }
        assert_eq!(csr.range(3), (0, 0));
    }
}
