//! Weighted contact participants of the packed AVBD scene (#350 M4).
//!
//! A vertex–triangle or edge–edge soft contact has more than one particle on a
//! side. The pair record keeps its two endpoint words (the first participant on
//! each side, used for identity and dual ownership) and references a range of
//! `[vertex, weight]` entries in a side list:
//!
//! `[pairs][points][joints][joint incidence][sides][elements][element incidence]`
//!
//! The list sits before the element region so the element tail keeps its
//! "runs to the end of the scene" shape for readback reconstruction.

use super::GpuContactScene;
use super::GpuContactSceneError;
use super::GpuContactSide;
use super::GpuPairSides;
use super::f32_index;

/// Words per weighted participant entry.
pub(crate) const SIDE_WORDS: usize = ornis_gpu_avbd::SCENE_SIDE_WORDS as usize;
/// Offset of the participant vertex inside an entry.
pub(crate) const SIDE_VERTEX: usize = ornis_gpu_avbd::SCENE_SIDE_VERTEX as usize;
/// Offset of the participant weight inside an entry.
pub(crate) const SIDE_WEIGHT: usize = ornis_gpu_avbd::SCENE_SIDE_WEIGHT as usize;
/// Offset of the side-A range inside a pair record.
pub(crate) const PAIR_SIDE_A: usize = ornis_gpu_avbd::SCENE_PAIR_SIDE_A as usize;
/// Offset of the side-A count inside a pair record.
pub(crate) const PAIR_SIDE_A_COUNT: usize = ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize;
/// Offset of the side-B range inside a pair record.
pub(crate) const PAIR_SIDE_B: usize = ornis_gpu_avbd::SCENE_PAIR_SIDE_B as usize;
/// Offset of the side-B count inside a pair record.
pub(crate) const PAIR_SIDE_B_COUNT: usize = ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize;

impl GpuContactScene {
    /// Append the weighted participant list and wire each pair's side ranges.
    ///
    /// Must run after [`GpuContactScene::attach_joint_incidence`] and before
    /// [`GpuContactScene::attach_elements`]: the side list is the scene tail
    /// up to that point. `pair_sides` is one entry per packed pair (legacy
    /// pairs keep the all-zero default), `sides` is the shared participant
    /// list they index.
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::MalformedSideRegion`] when a pair range
    /// is outside the participant list or the scene has already grown an
    /// element region, and [`GpuContactSceneError::IndexNotExact`] for a value
    /// that cannot cross the `f32` ABI.
    pub fn attach_sides(
        &mut self,
        pair_sides: &[GpuPairSides],
        sides: &[GpuContactSide],
    ) -> Result<(), GpuContactSceneError> {
        let malformed = |pair: usize, start: u32, count: u32, sides: usize| {
            GpuContactSceneError::MalformedSideRegion {
                pair,
                start,
                count,
                sides,
            }
        };
        if pair_sides.len() != self.pairs || self.elements != 0 || self.sides != 0 {
            return Err(malformed(0, 0, 0, self.sides));
        }
        for (pair, range) in pair_sides.iter().enumerate() {
            let a_end = range.a_start as usize + range.a_count as usize;
            let b_end = range.b_start as usize + range.b_count as usize;
            if a_end > sides.len() || b_end > sides.len() {
                return Err(malformed(
                    pair,
                    range.a_start.max(range.b_start),
                    range.a_count + range.b_count,
                    sides.len(),
                ));
            }
        }
        let base = self.words.len();
        self.sides_off = base;
        self.words.resize(base + sides.len() * SIDE_WORDS, 0.0);
        for (index, side) in sides.iter().enumerate() {
            let word = base + index * SIDE_WORDS;
            self.words[word + SIDE_VERTEX] = f32_index(side.vertex as usize, "side.vertex")?;
            self.words[word + SIDE_WEIGHT] = side.weight;
        }
        for (pair, range) in pair_sides.iter().enumerate() {
            let pair_base = pair * super::PAIR_WORDS;
            self.words[pair_base + PAIR_SIDE_A] = f32_index(range.a_start as usize, "pair.side_a")?;
            self.words[pair_base + PAIR_SIDE_A_COUNT] =
                f32_index(range.a_count as usize, "pair.side_a_count")?;
            self.words[pair_base + PAIR_SIDE_B] = f32_index(range.b_start as usize, "pair.side_b")?;
            self.words[pair_base + PAIR_SIDE_B_COUNT] =
                f32_index(range.b_count as usize, "pair.side_b_count")?;
        }
        self.sides = sides.len();
        // The element region starts after the participant list.
        self.elements_off = self.words.len();
        self.element_incidence_off = self.words.len();
        self.element_incidence = 0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(a: u32, b: u32) -> crate::gpu::GpuContactPair {
        super::super::tests::pair(a, b, 0, 1)
    }

    fn point() -> crate::gpu::GpuContactPoint {
        super::super::tests::point()
    }

    #[test]
    fn side_list_is_written_at_the_pair_and_scene_offsets() {
        let mut scene = GpuContactScene::pack(&[pair(0, 2)], &[point()]).expect("scene");
        let pair_sides = [GpuPairSides {
            a_start: 0,
            a_count: 1,
            b_start: 1,
            b_count: 3,
        }];
        let sides = [
            GpuContactSide {
                vertex: 0,
                weight: 1.0,
            },
            GpuContactSide {
                vertex: 2,
                weight: 0.25,
            },
            GpuContactSide {
                vertex: 3,
                weight: 0.25,
            },
            GpuContactSide {
                vertex: 4,
                weight: 0.5,
            },
        ];
        scene.attach_sides(&pair_sides, &sides).expect("sides");
        assert_eq!(scene.sides, 4);
        assert_eq!(scene.sides_off, scene.points_off + 16);
        let base = scene.sides_off;
        assert_eq!(scene.words[base + SIDE_VERTEX], 0.0);
        assert_eq!(scene.words[base + SIDE_WEIGHT], 1.0);
        assert_eq!(scene.words[base + 3 * SIDE_WORDS + SIDE_VERTEX], 4.0);
        assert_eq!(scene.words[base + 3 * SIDE_WORDS + SIDE_WEIGHT], 0.5);
        assert_eq!(scene.words[PAIR_SIDE_A], 0.0);
        assert_eq!(scene.words[PAIR_SIDE_A_COUNT], 1.0);
        assert_eq!(scene.words[PAIR_SIDE_B], 1.0);
        assert_eq!(scene.words[PAIR_SIDE_B_COUNT], 3.0);
        // The element region now starts after the side list.
        assert_eq!(scene.elements_off, base + 4 * SIDE_WORDS);
    }

    #[test]
    fn out_of_range_side_ranges_are_rejected() {
        let mut scene = GpuContactScene::pack(&[pair(0, 1)], &[point()]).expect("scene");
        let bad = [GpuPairSides {
            a_start: 0,
            a_count: 2,
            ..GpuPairSides::default()
        }];
        assert!(matches!(
            scene.attach_sides(
                &bad,
                &[GpuContactSide {
                    vertex: 0,
                    weight: 1.0
                }]
            ),
            Err(GpuContactSceneError::MalformedSideRegion { .. })
        ));
    }
}
