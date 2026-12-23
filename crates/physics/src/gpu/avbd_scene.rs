//! Device-side contact scene: pairs and points packed for the kernel.
//!
//! The kernel rebuilds each body's rows from live poses, so it needs the
//! contact scene itself on the device — not pre-stamped rows. This module owns
//! that packing and its layout, mirrored as `const`s in `avbd_multi`'s kernel
//! (`crates/gpu-avbd`).
//!
//! # Why a scene, not rows
//!
//! Rows depend on poses: a lever is `R·r_local`, a residual is
//! `pos − pos0`. Stamping them on the host forces a host round trip per
//! iteration, which is what kept the device path slower than the CPU sweep.
//! Packing the *inputs* instead lets the kernel stamp, solve and integrate in
//! one dispatch chain.
//!
//! # Layout
//!
//! Two regions in one `f32` buffer, each body-indexed by a CSR range:
//!
//! - `pairs`: `PAIR_WORDS` per contact pair — `[a, b, n.xyz, mu.x, mu.y, gap,
//!   point_start, point_count, dual_owner, t1.xyz, mu_roll, mu_spin]`. Only the
//!   first non-empty directed record for a point range owns dual writes, so
//!   duplicated endpoint adjacency cannot accumulate the same multiplier twice.
//!   Empty records never reserve the range shared with the next manifold.
//! - `points`: `POINT_WORDS` per contact point — `[ra.xyz, rb.xyz, lam.xyz,
//!   pen.xyz, stuck, roll_lam.xyz]`.
//!
//! Per body the system record carries `[pair_start, pair_count]` into `pairs`,
//! so a body touches only its own pairs instead of scanning the scene.
//!
//! Joints get the same treatment: [`GpuContactScene::attach_joint_incidence`]
//! appends a CSR body→joint list after the joint records, and the system
//! record carries `[joint_start, joint_count]`. The kernel derives the list
//! offset from the joint region offset and count already in the uniform.
//!
//! # Element region (#350)
//!
//! Elastic elements are appended after the weighted contact side list:
//! `[pairs][points][joints][joint incidence][sides][elements][element
//! incidence]`. A particle reads its elements through a per-particle CSR
//! range carried in the system record's `row_start`/`row_count` words,
//! exactly like a rigid body reads host rows. Every element kind is staged
//! since M3; the region is empty when a body has no elements.

/// Largest integer exactly representable in an `f32` index lane.
pub(crate) const F32_EXACT_MAX: usize = 1 << 24;

/// Decode one exact non-negative integer from an `f32` ABI lane.
pub(crate) fn exact_u32(word: f32) -> Option<u32> {
    (word.is_finite() && word >= 0.0 && word <= F32_EXACT_MAX as f32 && word.fract() == 0.0)
        .then_some(word as u32)
}

/// Words per packed contact pair.
pub(crate) const PAIR_WORDS: usize = ornis_gpu_avbd::SCENE_PAIR_WORDS as usize;
/// Offset of body A's index.
pub(crate) const PAIR_A: usize = ornis_gpu_avbd::SCENE_PAIR_A as usize;
/// Offset of body B's index.
pub(crate) const PAIR_B: usize = ornis_gpu_avbd::SCENE_PAIR_B as usize;
/// Offset of the contact normal.
pub(crate) const PAIR_N: usize = ornis_gpu_avbd::SCENE_PAIR_N as usize;
/// Offset of the tangent-frame friction coefficients `[mu1, mu2]`.
pub(crate) const PAIR_MU: usize = ornis_gpu_avbd::SCENE_PAIR_MU as usize;
/// Offset of the signed witness gap.
pub(crate) const PAIR_GAP: usize = ornis_gpu_avbd::SCENE_PAIR_GAP as usize;
/// Offset of the first point of this pair inside `points`.
pub(crate) const PAIR_POINT_START: usize = ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize;
/// Offset of this pair's point count.
pub(crate) const PAIR_POINT_COUNT: usize = ornis_gpu_avbd::SCENE_PAIR_POINT_COUNT as usize;
/// Offset of the flag selecting the one directed record that writes dual state.
pub(crate) const PAIR_DUAL_OWNER: usize = ornis_gpu_avbd::SCENE_PAIR_DUAL_OWNER as usize;
/// Offset of the friction frame's primary tangent `t1`.
pub(crate) const PAIR_T1: usize = ornis_gpu_avbd::SCENE_PAIR_T1 as usize;
/// Offset of the pair's rolling-resistance coefficient.
pub(crate) const PAIR_MU_ROLL: usize = ornis_gpu_avbd::SCENE_PAIR_MU_ROLL as usize;
/// Offset of the pair's torsional-resistance coefficient.
pub(crate) const PAIR_MU_SPIN: usize = ornis_gpu_avbd::SCENE_PAIR_MU_SPIN as usize;
/// Words per packed contact point.
pub(crate) const POINT_WORDS: usize = ornis_gpu_avbd::SCENE_POINT_WORDS as usize;
/// Offset of the A-side material anchor.
pub(crate) const POINT_RA: usize = ornis_gpu_avbd::SCENE_POINT_RA as usize;
/// Offset of the B-side material anchor.
pub(crate) const POINT_RB: usize = ornis_gpu_avbd::SCENE_POINT_RB as usize;
/// Offset of the normal dual `lambda`.
pub(crate) const POINT_LAM: usize = ornis_gpu_avbd::SCENE_POINT_LAM as usize;
/// Offset of the per-axis penalty.
pub(crate) const POINT_PEN: usize = ornis_gpu_avbd::SCENE_POINT_PEN as usize;
/// Reserved offset of the static-grip flag for device-side dual updates.
pub(crate) const POINT_STUCK: usize = ornis_gpu_avbd::SCENE_POINT_STUCK as usize;
/// Reserved offset of rolling/torsion dual memory for device-side dual updates.
pub(crate) const POINT_ROLL_LAM: usize = ornis_gpu_avbd::SCENE_POINT_ROLL_LAM as usize;
use super::avbd_joint::{GpuJoint, JOINT_WORDS};

mod element;
mod error;
mod side;

pub use element::GpuElement;
pub(crate) use element::{ELEMENT_KIND, ELEMENT_V0, ELEMENT_VERTEX_COUNT, ELEMENT_WORDS};
pub use error::GpuContactSceneError;

pub(crate) fn f32_index(value: usize, field: &'static str) -> Result<f32, GpuContactSceneError> {
    if value > F32_EXACT_MAX {
        return Err(GpuContactSceneError::IndexNotExact { field, value });
    }
    Ok(value as f32)
}

/// One contact point ready for the kernel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuContactPoint {
    /// Material anchor on body A, in A's local frame.
    pub ra: [f32; 3],
    /// Material anchor on body B, in B's local frame.
    pub rb: [f32; 3],
    /// Normal dual accumulated so far.
    pub lam: [f32; 3],
    /// Per-axis penalty stiffness.
    pub pen: [f32; 3],
    /// Static grip held from the previous step.
    pub stuck: bool,
    /// Rolling/torsion dual memory `[roll_t1, roll_t2, spin_n]`.
    pub roll_lam: [f32; 3],
}

/// One contact pair ready for the kernel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuContactPair {
    /// Body A index.
    pub a: u32,
    /// Body B index.
    pub b: u32,
    /// Contact normal (B → A, unit); the primal push on B is `-n`.
    pub n: [f32; 3],
    /// Coulomb coefficients along the tangent frame.
    pub mu: [f32; 2],
    /// Signed witness gap (`negative` = penetrating).
    pub gap: f32,
    /// First point of this pair inside the point region.
    pub point_start: u32,
    /// Number of points this pair contributes.
    pub point_count: u32,
    /// Primary friction tangent (unit, in the contact plane); the second
    /// tangent is `t1 × n`. The host projects the same body-A-wins axis as the
    /// CPU `friction_frame`, so isotropic pairs get `tangent_basis(n)`.
    ///
    /// Precondition: `t1` is finite, unit length and perpendicular to `n`;
    /// the kernel does not renormalize. It is packed once per upload and stays
    /// frozen across the device iteration loop (see `SCENE_PAIR_T1` in
    /// `crates/gpu-avbd`).
    pub t1: [f32; 3],
    /// Rolling-resistance coefficient (`max` over both bodies).
    pub mu_roll: f32,
    /// Torsional-resistance coefficient (`max` over both bodies).
    pub mu_spin: f32,
}

/// One weighted contact participant ready for the kernel (#350 M4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuContactSide {
    /// Unified vertex index.
    pub vertex: u32,
    /// Row weight (barycentric coordinate, edge parameter or 1).
    pub weight: f32,
}

/// Weighted participant ranges of one packed contact pair (#350 M4).
///
/// All-zero counts mean the pair keeps the legacy two-endpoint form
/// (`a`/`b` plus material anchors).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPairSides {
    /// First side-A entry in the side list.
    pub a_start: u32,
    /// Side-A entries.
    pub a_count: u32,
    /// First side-B entry.
    pub b_start: u32,
    /// Side-B entries.
    pub b_count: u32,
}

/// Packed contact scene: pairs, points and supported joint records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuContactScene {
    /// Packed `f32` words: pairs then points.
    pub words: Vec<f32>,
    /// Word offset of the point region.
    pub points_off: usize,
    /// Number of pair incidence records: one per endpoint of an ordinary
    /// contact, one per participant of a weighted contact.
    pub pairs: usize,
    /// Number of points.
    pub points: usize,
    /// Word offset of the joint region.
    pub joints_off: usize,
    /// Number of supported joint records.
    pub joints: usize,
    /// Word offset of the body→joint incidence list (`joints_off + joints *
    /// JOINT_WORDS` once attached).
    pub joint_incidence_off: usize,
    /// Entries in the body→joint incidence list: one per body each joint row
    /// acts on (two per ordinary joint, up to four for a gear).
    pub joint_incidence: usize,
    /// Word offset of the element region, after the joint incidence list
    /// (#350). Without elements this is the end of the scene.
    pub elements_off: usize,
    /// Element records in the region.
    pub elements: usize,
    /// Word offset of the vertex→element incidence list (`elements_off +
    /// elements * ELEMENT_WORDS`).
    pub element_incidence_off: usize,
    /// Entries in the vertex→element incidence list.
    pub element_incidence: usize,
    /// Word offset of the weighted contact side list, between the joint
    /// incidence list and the element region (#350 M4).
    pub sides_off: usize,
    /// Weighted participant entries in the side list.
    pub sides: usize,
}

fn validate_scene_inputs(
    pairs: &[GpuContactPair],
    points: &[GpuContactPoint],
    joints: &[GpuJoint],
) -> Result<(), GpuContactSceneError> {
    f32_index(pairs.len(), "pairs")?;
    f32_index(points.len(), "points")?;
    f32_index(joints.len(), "joints")?;
    for pair in pairs {
        validate_pair(pair, points.len())?;
    }
    for (index, joint) in joints.iter().enumerate() {
        super::avbd_joint::validate_joint(joint)?;
        joint.device_bodies(index, joints)?;
    }
    Ok(())
}

impl GpuContactScene {
    /// Pack pairs and their points into the kernel's layout.
    ///
    /// Pairs are emitted in the caller's order; each pair records the slice of
    /// the point region it owns, so the kernel walks `[start, start + count)`.
    ///
    /// # Errors
    /// Returns an error when an index is not exact in `f32`, a point range is
    /// invalid, or a shader word offset does not fit `u32`.
    pub fn pack(
        pairs: &[GpuContactPair],
        points: &[GpuContactPoint],
    ) -> Result<Self, GpuContactSceneError> {
        Self::pack_with_joints(pairs, points, &[])
    }

    /// Pack contact pairs/points followed by joint records.
    ///
    /// # Errors
    /// Returns an error for invalid point ranges, self-contacts/joints, indices
    /// that are inexact in `f32`, or word offsets outside the shader `u32` ABI.
    pub fn pack_with_joints(
        pairs: &[GpuContactPair],
        points: &[GpuContactPoint],
        joints: &[GpuJoint],
    ) -> Result<Self, GpuContactSceneError> {
        validate_scene_inputs(pairs, points, joints)?;
        let points_off = pairs
            .len()
            .checked_mul(PAIR_WORDS)
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        let point_words = points
            .len()
            .checked_mul(POINT_WORDS)
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        let joints_off = points_off
            .checked_add(point_words)
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        let joint_words = joints
            .len()
            .checked_mul(JOINT_WORDS)
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        let total_words = joints_off
            .checked_add(joint_words)
            .ok_or(GpuContactSceneError::WordOffsetOverflow(usize::MAX))?;
        u32::try_from(total_words)
            .map_err(|_| GpuContactSceneError::WordOffsetOverflow(total_words))?;

        let mut words = vec![0.0f32; points_off];
        pack_pairs(&mut words, pairs)?;
        words.resize(joints_off, 0.0);
        pack_points(&mut words, points_off, points);
        words.resize(total_words, 0.0);
        super::avbd_joint::write_joints(&mut words, joints_off, joints)?;
        Ok(Self {
            words,
            points_off,
            pairs: pairs.len(),
            points: points.len(),
            joints_off,
            joints: joints.len(),
            joint_incidence_off: total_words,
            joint_incidence: 0,
            // No elements are packed yet; the region starts after the joint
            // records and moves past the incidence list when it is attached.
            elements_off: total_words,
            elements: 0,
            element_incidence_off: total_words,
            element_incidence: 0,
            sides_off: total_words,
            sides: 0,
        })
    }

    /// Point-region offset in the shader's `u32` uniform ABI.
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::WordOffsetOverflow`] for a manually
    /// constructed scene whose offset does not fit `u32`.
    pub fn points_off_u32(&self) -> Result<u32, GpuContactSceneError> {
        u32::try_from(self.points_off)
            .map_err(|_| GpuContactSceneError::WordOffsetOverflow(self.points_off))
    }

    /// Joint-region offset in the shader's `u32` uniform ABI.
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::WordOffsetOverflow`] for a manually
    /// constructed scene whose offset does not fit `u32`.
    pub fn joints_off_u32(&self) -> Result<u32, GpuContactSceneError> {
        u32::try_from(self.joints_off)
            .map_err(|_| GpuContactSceneError::WordOffsetOverflow(self.joints_off))
    }

    /// Element-region offset in the shader's `u32` uniform ABI.
    ///
    /// # Errors
    /// Returns [`GpuContactSceneError::WordOffsetOverflow`] for a manually
    /// constructed scene whose offset does not fit `u32`.
    pub fn elements_off_u32(&self) -> Result<u32, GpuContactSceneError> {
        u32::try_from(self.elements_off)
            .map_err(|_| GpuContactSceneError::WordOffsetOverflow(self.elements_off))
    }
}

fn validate_pair(pair: &GpuContactPair, points: usize) -> Result<(), GpuContactSceneError> {
    if pair.a == pair.b {
        return Err(GpuContactSceneError::SelfContact { body: pair.a });
    }
    f32_index(pair.a as usize, "pair.a")?;
    f32_index(pair.b as usize, "pair.b")?;
    f32_index(pair.point_start as usize, "pair.point_start")?;
    f32_index(pair.point_count as usize, "pair.point_count")?;
    let in_bounds = (pair.point_start as usize)
        .checked_add(pair.point_count as usize)
        .is_some_and(|end| end <= points);
    if !in_bounds {
        return Err(GpuContactSceneError::PointRangeOutOfBounds {
            start: pair.point_start,
            count: pair.point_count,
            points,
        });
    }
    Ok(())
}

/// Write the pair region, marking one dual owner per non-empty point range.
fn pack_pairs(words: &mut [f32], pairs: &[GpuContactPair]) -> Result<(), GpuContactSceneError> {
    let mut dual_point_ranges = std::collections::HashSet::new();
    for (index, pair) in pairs.iter().enumerate() {
        let base = index * PAIR_WORDS;
        words[base + PAIR_A] = f32_index(pair.a as usize, "pair.a")?;
        words[base + PAIR_B] = f32_index(pair.b as usize, "pair.b")?;
        words[base + PAIR_N] = pair.n[0];
        words[base + PAIR_N + 1] = pair.n[1];
        words[base + PAIR_N + 2] = pair.n[2];
        words[base + PAIR_MU] = pair.mu[0];
        words[base + PAIR_MU + 1] = pair.mu[1];
        words[base + PAIR_GAP] = pair.gap;
        words[base + PAIR_T1] = pair.t1[0];
        words[base + PAIR_T1 + 1] = pair.t1[1];
        words[base + PAIR_T1 + 2] = pair.t1[2];
        words[base + PAIR_MU_ROLL] = pair.mu_roll;
        words[base + PAIR_MU_SPIN] = pair.mu_spin;
        words[base + PAIR_POINT_START] = f32_index(pair.point_start as usize, "pair.point_start")?;
        words[base + PAIR_POINT_COUNT] = f32_index(pair.point_count as usize, "pair.point_count")?;
        words[base + PAIR_DUAL_OWNER] =
            if pair.point_count > 0 && dual_point_ranges.insert(pair.point_start) {
                1.0
            } else {
                0.0
            };
    }
    Ok(())
}

/// Write the point region: anchors, normal duals, per-axis penalties, grip
/// flag and rolling/torsion dual memory.
fn pack_points(words: &mut [f32], points_off: usize, points: &[GpuContactPoint]) {
    for (index, point) in points.iter().enumerate() {
        let base = points_off + index * POINT_WORDS;
        words[base + POINT_RA] = point.ra[0];
        words[base + POINT_RA + 1] = point.ra[1];
        words[base + POINT_RA + 2] = point.ra[2];
        words[base + POINT_RB] = point.rb[0];
        words[base + POINT_RB + 1] = point.rb[1];
        words[base + POINT_RB + 2] = point.rb[2];
        words[base + POINT_LAM] = point.lam[0];
        words[base + POINT_LAM + 1] = point.lam[1];
        words[base + POINT_LAM + 2] = point.lam[2];
        words[base + POINT_PEN] = point.pen[0];
        words[base + POINT_PEN + 1] = point.pen[1];
        words[base + POINT_PEN + 2] = point.pen[2];
        words[base + POINT_STUCK] = if point.stuck { 1.0 } else { 0.0 };
        words[base + POINT_ROLL_LAM] = point.roll_lam[0];
        words[base + POINT_ROLL_LAM + 1] = point.roll_lam[1];
        words[base + POINT_ROLL_LAM + 2] = point.roll_lam[2];
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // pair is shared with the packed-scene tests: one constructor for the
    // kernel-layout fixture keeps identical test records in one place.
    pub(crate) fn pair(a: u32, b: u32, start: u32, count: u32) -> GpuContactPair {
        GpuContactPair {
            a,
            b,
            n: [0.0, 1.0, 0.0],
            mu: [0.5, 0.5],
            gap: -0.01,
            point_start: start,
            point_count: count,
            t1: [1.0, 0.0, 0.0],
            mu_roll: 0.25,
            mu_spin: 0.5,
        }
    }

    pub(crate) fn point() -> GpuContactPoint {
        GpuContactPoint {
            ra: [0.1, 0.0, 0.0],
            rb: [-0.1, 0.0, 0.0],
            lam: [-1.0, 0.2, 0.0],
            pen: [100.0, 10.0, 10.0],
            stuck: true,
            roll_lam: [0.1, -0.2, 0.3],
        }
    }

    #[test]
    fn pair_record_keeps_the_legacy_prefix_and_appends_the_side_ranges() {
        // The M4 side-range words extend the M0 record: every legacy lane
        // keeps its offset, so a pre-M4 reader sees the same prefix.
        let legacy = [
            ("a", PAIR_A, 0),
            ("b", PAIR_B, 1),
            ("n", PAIR_N, 2),
            ("mu", PAIR_MU, 5),
            ("gap", PAIR_GAP, 7),
            ("point_start", PAIR_POINT_START, 8),
            ("point_count", PAIR_POINT_COUNT, 9),
            ("dual_owner", PAIR_DUAL_OWNER, 10),
            ("t1", PAIR_T1, 11),
            ("mu_roll", PAIR_MU_ROLL, 14),
            ("mu_spin", PAIR_MU_SPIN, 15),
        ];
        for (name, actual, expected) in legacy {
            assert_eq!(actual, expected, "legacy pair word {name}");
        }
        let m4 = [
            ("side_a", ornis_gpu_avbd::SCENE_PAIR_SIDE_A, 16),
            ("side_a_count", ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT, 17),
            ("side_b", ornis_gpu_avbd::SCENE_PAIR_SIDE_B, 18),
            ("side_b_count", ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT, 19),
            ("pair_words", PAIR_WORDS as u32, 20),
        ];
        for (name, actual, expected) in m4 {
            assert_eq!(actual, expected, "M4 pair word {name}");
        }
        // The side ranges land in those words and the participant list follows
        // the pair/point region.
        let mut scene =
            GpuContactScene::pack(&[pair(0, 1, 0, 1)], &[point()]).expect("packed scene");
        scene
            .attach_sides(
                &[GpuPairSides {
                    a_start: 0,
                    a_count: 1,
                    b_start: 1,
                    b_count: 1,
                }],
                &[
                    GpuContactSide {
                        vertex: 0,
                        weight: 1.0,
                    },
                    GpuContactSide {
                        vertex: 1,
                        weight: 1.0,
                    },
                ],
            )
            .expect("side list");
        assert_eq!(scene.sides, 2);
        assert_eq!(scene.sides_off, scene.points_off + POINT_WORDS);
        assert_eq!(scene.words[super::side::PAIR_SIDE_A], 0.0);
        assert_eq!(scene.words[super::side::PAIR_SIDE_A_COUNT], 1.0);
        assert_eq!(scene.words[super::side::PAIR_SIDE_B], 1.0);
        assert_eq!(scene.words[super::side::PAIR_SIDE_B_COUNT], 1.0);
        assert_eq!(scene.words[scene.sides_off], 0.0);
        assert_eq!(scene.words[scene.sides_off + 1], 1.0);
    }

    #[test]
    fn pack_lays_pairs_then_points() {
        let scene = GpuContactScene::pack(
            &[pair(0, 1, 0, 2), pair(1, 2, 2, 1)],
            &[point(), point(), point()],
        )
        .expect("valid scene");
        assert_eq!(scene.pairs, 2);
        assert_eq!(scene.points, 3);
        assert_eq!(scene.points_off, 2 * PAIR_WORDS);
        assert_eq!(scene.words.len(), 2 * PAIR_WORDS + 3 * POINT_WORDS);
        // `pack` alone stages no element region: it is the end of the scene
        // until `attach_elements` appends records.
        assert_eq!(scene.elements, 0);
        assert_eq!(scene.elements_off, scene.words.len());
        // First pair's header.
        assert_eq!(scene.words[PAIR_A], 0.0);
        assert_eq!(scene.words[PAIR_B], 1.0);
        assert_eq!(scene.words[PAIR_POINT_START], 0.0);
        assert_eq!(scene.words[PAIR_POINT_COUNT], 2.0);
        // Second pair points past the first.
        let second = PAIR_WORDS;
        assert_eq!(scene.words[second + PAIR_A], 1.0);
        assert_eq!(scene.words[second + PAIR_POINT_START], 2.0);
        // First point's fields land where the offsets say.
        let p0 = scene.points_off;
        assert_eq!(scene.words[p0 + POINT_RA], 0.1);
        assert_eq!(scene.words[p0 + POINT_LAM], -1.0);
        assert_eq!(scene.words[p0 + POINT_PEN], 100.0);
        assert_eq!(scene.words[p0 + POINT_STUCK], 1.0);
        assert_eq!(scene.words[p0 + POINT_ROLL_LAM], 0.1);
        assert_eq!(scene.words[p0 + POINT_ROLL_LAM + 2], 0.3);
    }

    #[test]
    fn pair_record_carries_the_friction_frame_and_resistance_coefficients() {
        let scene = GpuContactScene::pack(&[pair(0, 1, 0, 1)], &[point()]).expect("valid scene");
        assert_eq!(PAIR_WORDS, ornis_gpu_avbd::SCENE_PAIR_WORDS as usize);
        assert_eq!(
            scene.words[..PAIR_WORDS],
            [
                0.0, 1.0, 0.0, 1.0, 0.0, 0.5, 0.5, -0.01, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.25, 0.5,
                0.0, 0.0, 0.0, 0.0
            ],
            "no two pair fields may share a word"
        );
    }

    #[test]
    fn duplicated_pair_records_have_one_dual_owner() {
        let scene = GpuContactScene::pack(
            &[pair(0, 1, 0, 1), pair(0, 1, 0, 1), pair(1, 2, 1, 1)],
            &[point(), point()],
        )
        .expect("valid scene");
        let owners: Vec<_> = (0..scene.pairs)
            .map(|index| scene.words[index * PAIR_WORDS + PAIR_DUAL_OWNER])
            .collect();
        assert_eq!(owners, [1.0, 0.0, 1.0]);
    }

    #[test]
    fn empty_pairs_never_steal_dual_ownership_in_either_adjacency_order() {
        let empty = pair(0, 1, 0, 0);
        let real = pair(0, 1, 0, 1);
        for pairs in [
            vec![empty, real, real, empty],
            vec![real, empty, empty, real],
        ] {
            let scene = GpuContactScene::pack(&pairs, &[point()]).expect("valid scene");
            let owners: Vec<_> = pairs
                .iter()
                .enumerate()
                .filter(|(_, pair)| pair.point_count > 0)
                .map(|(index, _)| scene.words[index * PAIR_WORDS + PAIR_DUAL_OWNER])
                .collect();
            assert_eq!(
                owners.iter().filter(|owner| **owner > 0.5).count(),
                1,
                "exactly one non-empty directed record must own the point range"
            );
            for (index, pair) in pairs.iter().enumerate() {
                if pair.point_count == 0 {
                    assert_eq!(scene.words[index * PAIR_WORDS + PAIR_DUAL_OWNER], 0.0);
                }
            }
        }
    }

    #[test]
    fn empty_scene_packs_to_nothing() {
        let scene = GpuContactScene::pack(&[], &[]).expect("empty scene is valid");
        assert_eq!(scene.words.len(), 0);
        assert_eq!(scene.points_off, 0);
        assert_eq!(scene.pairs, 0);
        assert_eq!(scene.points, 0);
    }

    #[test]
    fn pair_without_points_is_legal() {
        let scene = GpuContactScene::pack(&[pair(0, 1, 0, 0)], &[]).expect("empty point range");
        assert_eq!(scene.points_off, PAIR_WORDS);
        assert_eq!(scene.words[PAIR_POINT_COUNT], 0.0);
        assert_eq!(scene.words.len(), PAIR_WORDS);
    }

    #[test]
    fn inexact_f32_indices_are_rejected() {
        let invalid = pair(F32_EXACT_MAX as u32 + 1, 0, 0, 0);
        assert_eq!(
            GpuContactScene::pack(&[invalid], &[]),
            Err(GpuContactSceneError::IndexNotExact {
                field: "pair.a",
                value: F32_EXACT_MAX + 1,
            })
        );
    }

    #[test]
    fn self_contacts_are_rejected() {
        assert_eq!(
            GpuContactScene::pack(&[pair(1, 1, 0, 0)], &[]),
            Err(GpuContactSceneError::SelfContact { body: 1 })
        );
    }

    #[test]
    fn point_ranges_are_checked_against_the_input() {
        assert_eq!(
            GpuContactScene::pack(&[pair(0, 1, 1, 1)], &[]),
            Err(GpuContactSceneError::PointRangeOutOfBounds {
                start: 1,
                count: 1,
                points: 0,
            })
        );
    }
}
