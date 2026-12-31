//! The paged index pool behind a shared DAG geometry (#385): free
//! word ranges and each cluster's slot, best-fit in, neighbours
//! merged out.

/// The paged index pool behind a shared DAG geometry (#385): the free
/// word ranges of the geometry's indices buffer and where each
/// cluster's indices currently live. Allocations are best-fit;
/// releases merge neighbours, so a fully evicted pool is one hole
/// again.
pub(crate) struct ClusterPool {
    /// Word offset and length handed to each cluster slot.
    slots: Vec<Option<(u32, u32)>>,
    /// Free ranges, disjoint and sorted by offset.
    free: Vec<(u32, u32)>,
    /// Words currently handed out.
    used_words: u32,
}

impl ClusterPool {
    /// An empty pool of `capacity_words` for `clusters` clusters.
    pub(super) fn new(capacity_words: u32, clusters: usize) -> Self {
        Self {
            slots: vec![None; clusters],
            free: vec![(0, capacity_words)],
            used_words: 0,
        }
    }

    /// Whether `cluster` holds a slot.
    pub(super) fn is_resident(&self, cluster: u32) -> bool {
        matches!(self.slots.get(cluster as usize), Some(Some(_)))
    }

    /// Words currently handed out.
    pub(super) fn used_words(&self) -> u32 {
        self.used_words
    }

    /// Hands `cluster` the smallest free range holding `words` and
    /// returns its offset; `None` when no hole fits (or the slot is
    /// taken or outside the pool).
    pub(super) fn alloc(&mut self, cluster: u32, words: u32) -> Option<u32> {
        let index = cluster as usize;
        if index >= self.slots.len() || self.slots[index].is_some() {
            return None;
        }
        if words == 0 {
            self.slots[index] = Some((0, 0));
            return Some(0);
        }
        let hole = self
            .free
            .iter()
            .enumerate()
            .filter(|&(_, &(_, len))| len >= words)
            .min_by_key(|&(_, &(_, len))| len)
            .map(|(hole, _)| hole)?;
        let (offset, len) = self.free[hole];
        if len == words {
            self.free.remove(hole);
        } else {
            self.free[hole] = (offset + words, len - words);
        }
        self.slots[index] = Some((offset, words));
        self.used_words += words;
        Some(offset)
    }

    /// Returns `cluster`'s range to the free list, merging neighbours
    /// (a release of a non-resident cluster is a no-op).
    pub(super) fn release(&mut self, cluster: u32) {
        let Some((offset, len)) = self.slots.get_mut(cluster as usize).and_then(Option::take)
        else {
            return;
        };
        self.used_words -= len;
        let at = self.free.partition_point(|&(off, _)| off < offset);
        self.free.insert(at, (offset, len));
        if at + 1 < self.free.len() && self.free[at].0 + self.free[at].1 == self.free[at + 1].0 {
            let (_, next_len) = self.free.remove(at + 1);
            self.free[at].1 += next_len;
        }
        if at > 0 && self.free[at - 1].0 + self.free[at - 1].1 == self.free[at].0 {
            let (_, len) = self.free.remove(at);
            self.free[at - 1].1 += len;
        }
    }
}
