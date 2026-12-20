//! The choice between the hierarchy walk and the pair test (#385).
//!
//! Both cull the same pairs (the walk's device gates hold it to the pair
//! test), so the choice is one of cost alone. The pair test is one
//! dispatch of one invocation per pair of a listed instance and a
//! cluster; the walk is two dispatches per depth of the hierarchy and two
//! for its pairs, each waiting on the one before, but visits only the
//! nodes and the clusters of the instances' LOD cuts. Few pairs leave the
//! walk's fixed cost of its passes unpaid: on the frame A/B's `dag_large`
//! scene (105 listed instances × 141 clusters, 14 805 pairs) the walk
//! takes 5–7 % longer on lavapipe and 6–14 % on M1, and on its `dag` scene
//! (179 634 pairs) the two are about even.
//!
//! [`DagWalkMode::Auto`], the default, decides by the pairs the pair test
//! would run: the listed count of the first level times its clusters.
//! Only the GPU knows the listed count, so a frame copies it out
//! ([`MappedCopy`]) and a later frame reads it without waiting on the
//! device: the choice follows the scene two or three frames late, and
//! until the first count arrives the frames test every pair. Hysteresis
//! (on from [`AUTO_WALK_PAIRS`], off below half of it) keeps a count near
//! the threshold from switching every frame.

use super::super::readback::MappedCopy;
use super::super::{MeshletCull, WORD_BYTES};
use crate::gpu_culling::Culler;
use crate::meshlet_cull::MeshletGeometry;

/// How the meshlet culling of a cluster DAG's geometry culls its first
/// level ([`MeshletCull::set_dag_walk`]). Geometry without a hierarchy
/// tests every pair under each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DagWalkMode {
    /// Every pair of a listed instance and a cluster: the culling before
    /// the walk, the frame A/B's in-run reference.
    Flat,
    /// The hierarchy walk whenever it fits the device.
    Walk,
    /// The walk while the pairs the pair test would run reach
    /// [`AUTO_WALK_PAIRS`] (see the `switch` module docs).
    #[default]
    Auto,
}

/// Pairs of a listed instance and a cluster from which
/// [`DagWalkMode::Auto`] turns the walk on: past the `dag` scene's 179 634,
/// where the walk only breaks even on lavapipe and still loses on M1.
pub const AUTO_WALK_PAIRS: u64 = 1 << 18;

/// Label of the listed count's mappable buffer.
const LABEL: &str = "meshlet walk switch readback";

/// Whether [`DagWalkMode::Auto`] walks once `pairs` were counted, having
/// walked (`walking`) until then, under the threshold `walk_pairs`
/// ([`AUTO_WALK_PAIRS`]; a running walk stops below half of it).
fn auto_walks(walking: bool, pairs: u64, walk_pairs: u64) -> bool {
    let threshold = if walking { walk_pairs / 2 } else { walk_pairs };
    pairs >= threshold
}

/// The pairs of `listed` instances (the culler's count, which also
/// counts those its `region` could not store) and `clusters` clusters.
fn pair_count(listed: u32, (region, clusters): (u32, u32)) -> u64 {
    u64::from(listed.min(region)) * u64::from(clusters)
}

/// The mode, the automatic choice, and the readback it follows.
pub(super) struct WalkSwitch {
    /// [`MeshletCull::set_dag_walk`].
    mode: DagWalkMode,
    /// [`AUTO_WALK_PAIRS`], lowered or raised only by the device gates.
    walk_pairs: u64,
    /// Whether [`DagWalkMode::Auto`] walks.
    walking: bool,
    /// The listed count's readback, built by the first copy.
    readback: Option<MappedCopy>,
    /// The region and the clusters of the copied frame.
    copied: (u32, u32),
}

impl Default for WalkSwitch {
    fn default() -> Self {
        Self {
            mode: DagWalkMode::default(),
            walk_pairs: AUTO_WALK_PAIRS,
            walking: false,
            readback: None,
            copied: (0, 0),
        }
    }
}

impl WalkSwitch {
    /// Whether the frame being staged walks: advances the readback under
    /// [`DagWalkMode::Auto`] and updates its choice once a count arrived.
    pub(super) fn walks(&mut self) -> bool {
        match self.mode {
            DagWalkMode::Flat => false,
            DagWalkMode::Walk => true,
            DagWalkMode::Auto => {
                let (walking, walk_pairs, copied) = (self.walking, self.walk_pairs, self.copied);
                let words = self.readback.as_ref().and_then(|copy| copy.poll());
                let listed = words.and_then(|words| words.first().copied());
                let pairs = listed.map(|listed| pair_count(listed, copied));
                self.walking =
                    pairs.map_or(walking, |pairs| auto_walks(walking, pairs, walk_pairs));
                self.walking
            }
        }
    }

    /// Records the copy of the listed count at word `count_word` of the
    /// culler's `args` into `encoder` for a frame of `region` slots over
    /// `clusters` first-level clusters, under [`DagWalkMode::Auto`] and
    /// while no readback is in flight.
    pub(super) fn copy(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        (args, count_word): (&wgpu::Buffer, u32),
        frame: (u32, u32),
    ) {
        let source = (args, u64::from(count_word) * WORD_BYTES, WORD_BYTES);
        let auto = self.mode == DagWalkMode::Auto;
        let readback = auto.then(|| {
            self.readback
                .get_or_insert_with(|| MappedCopy::new(device, LABEL))
        });
        let copied = readback.is_some_and(|readback| readback.copy(device, encoder, source));
        self.copied = if copied { frame } else { self.copied };
    }
}

impl MeshletCull {
    /// How the culling of a cluster DAG's first level runs (see
    /// [`DagWalkMode`]): through the hierarchy walk instead of testing
    /// every pair of a listed instance and a cluster (see the `walk`
    /// module docs), always ([`DagWalkMode::Walk`]), never
    /// ([`DagWalkMode::Flat`], the in-run reference of the frame A/B), or
    /// by the pairs ([`DagWalkMode::Auto`], the default). Geometry without
    /// a hierarchy tests every pair either way. Takes effect at the next
    /// [`stage`](Self::stage).
    pub fn set_dag_walk(&mut self, mode: DagWalkMode) {
        self.walk.switch.mode = mode;
    }

    /// Whether the last [`record`](Self::record) (or its occlusion or
    /// stream variant) culled through the hierarchy walk.
    #[must_use]
    pub fn walked(&self) -> bool {
        self.walk.walked
    }

    /// Replaces [`AUTO_WALK_PAIRS`] with `pairs` for
    /// [`DagWalkMode::Auto`], so the device gate turns the walk on (and
    /// keeps it off) over its small field.
    // qual:api — the meshlet parity gate (separate crate root) calls it.
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn set_auto_walk_pairs(&mut self, pairs: u64) {
        self.walk.switch.walk_pairs = pairs;
    }

    /// Records the copy of the listed count of the first level `culler`
    /// culled into `encoder` for the choice of a later frame (see
    /// [`WalkSwitch::copy`]), over `geometry` with a hierarchy only.
    pub(in super::super) fn copy_walk_count(
        &mut self,
        (device, encoder): (&wgpu::Device, &mut wgpu::CommandEncoder),
        culler: &Culler,
        geometry: &MeshletGeometry,
    ) {
        let first = self.records.first().filter(|_| geometry.tree.is_some());
        let count = first.map(|record| (record.count_word, record.region));
        let level = geometry.levels.first();
        let clusters = level.map_or(0, |level| level.end - level.start);
        let switch = &mut self.walk.switch;
        count.into_iter().for_each(|(count_word, region)| {
            let args = (&culler.args_buffer, count_word);
            switch.copy((device, &mut *encoder), args, (region, clusters));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{AUTO_WALK_PAIRS, auto_walks, pair_count};

    #[test]
    fn auto_walks_from_the_threshold_and_stops_below_its_half() {
        let walks = |walking, pairs| auto_walks(walking, pairs, AUTO_WALK_PAIRS);
        assert!(!walks(false, AUTO_WALK_PAIRS - 1));
        assert!(walks(false, AUTO_WALK_PAIRS));
        assert!(walks(true, AUTO_WALK_PAIRS - 1));
        assert!(walks(true, AUTO_WALK_PAIRS / 2));
        assert!(!walks(true, AUTO_WALK_PAIRS / 2 - 1));
        assert!(!auto_walks(false, u64::MAX - 1, u64::MAX));
        assert!(auto_walks(false, 0, 0));
    }

    #[test]
    fn the_pairs_count_the_stored_instances_only() {
        assert_eq!(pair_count(105, (4_096, 141)), 14_805);
        assert_eq!(pair_count(5_000, (4_096, 141)), 4_096 * 141);
        assert_eq!(
            pair_count(u32::MAX, (u32::MAX, u32::MAX)),
            u64::from(u32::MAX).pow(2)
        );
    }
}
