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
//!   point_start, point_count]`.
//! - `points`: `POINT_WORDS` per contact point — `[ra.xyz, rb.xyz, lam.xyz,
//!   pen.xyz, stuck, roll_lam.xyz]`.
//!
//! Per body the system record carries `[pair_start, pair_count]` into `pairs`,
//! so a body touches only its own pairs instead of scanning the scene.

use glam::Vec3;

/// Words per packed contact pair.
pub const PAIR_WORDS: usize = 12;
/// Offset of body A's index.
pub const PAIR_A: usize = 0;
/// Offset of body B's index.
pub const PAIR_B: usize = 1;
/// Offset of the contact normal.
pub const PAIR_N: usize = 2;
/// Offset of the tangent-frame friction coefficients `[mu1, mu2]`.
pub const PAIR_MU: usize = 5;
/// Offset of the signed witness gap.
pub const PAIR_GAP: usize = 7;
/// Offset of the first point of this pair inside `points`.
pub const PAIR_POINT_START: usize = 8;
/// Offset of this pair's point count.
pub const PAIR_POINT_COUNT: usize = 9;
/// Offset of the pair's first body's own index inside the CSR range (unused
/// by the kernel today, reserved so the record needs no repack later).
pub const PAIR_RESERVED: usize = 10;

/// Words per packed contact point.
pub const POINT_WORDS: usize = 16;
/// Offset of the A-side material anchor.
pub const POINT_RA: usize = 0;
/// Offset of the B-side material anchor.
pub const POINT_RB: usize = 3;
/// Offset of the normal dual `lambda`.
pub const POINT_LAM: usize = 6;
/// Offset of the per-axis penalty.
pub const POINT_PEN: usize = 9;
/// Offset of the static-grip flag (`1.0` stuck, `0.0` sliding).
pub const POINT_STUCK: usize = 12;
/// Offset of the rolling/torsion dual memory.
pub const POINT_ROLL_LAM: usize = 13;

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
    /// Contact normal (A → B, unit).
    pub n: [f32; 3],
    /// Coulomb coefficients along the tangent frame.
    pub mu: [f32; 2],
    /// Signed witness gap (`negative` = penetrating).
    pub gap: f32,
    /// First point of this pair inside the point region.
    pub point_start: u32,
    /// Number of points this pair contributes.
    pub point_count: u32,
}

/// Packed contact scene: pairs plus their points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GpuContactScene {
    /// Packed `f32` words: pairs then points.
    pub words: Vec<f32>,
    /// Word offset of the point region.
    pub points_off: usize,
    /// Number of pairs.
    pub pairs: usize,
    /// Number of points.
    pub points: usize,
}

impl GpuContactScene {
    /// Pack pairs and their points into the kernel's layout.
    ///
    /// Pairs are emitted in the caller's order; each pair records the slice of
    /// the point region it owns, so the kernel walks `[start, start + count)`.
    #[must_use]
    pub fn pack(pairs: &[GpuContactPair], points: &[GpuContactPoint]) -> Self {
        let mut words = vec![0.0f32; pairs.len() * PAIR_WORDS];
        for (index, pair) in pairs.iter().enumerate() {
            let base = index * PAIR_WORDS;
            words[base + PAIR_A] = pair.a as f32;
            words[base + PAIR_B] = pair.b as f32;
            words[base + PAIR_N] = pair.n[0];
            words[base + PAIR_N + 1] = pair.n[1];
            words[base + PAIR_N + 2] = pair.n[2];
            words[base + PAIR_MU] = pair.mu[0];
            words[base + PAIR_MU + 1] = pair.mu[1];
            words[base + PAIR_GAP] = pair.gap;
            words[base + PAIR_POINT_START] = pair.point_start as f32;
            words[base + PAIR_POINT_COUNT] = pair.point_count as f32;
        }
        let points_off = words.len();
        words.resize(points_off + points.len() * POINT_WORDS, 0.0);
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
        Self {
            words,
            points_off,
            pairs: pairs.len(),
            points: points.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(a: u32, b: u32, start: u32, count: u32) -> GpuContactPair {
        GpuContactPair {
            a,
            b,
            n: [0.0, 1.0, 0.0],
            mu: [0.5, 0.5],
            gap: -0.01,
            point_start: start,
            point_count: count,
        }
    }

    fn point() -> GpuContactPoint {
        GpuContactPoint {
            ra: [0.1, 0.0, 0.0],
            rb: [-0.1, 0.0, 0.0],
            lam: [-1.0, 0.2, 0.0],
            pen: [100.0, 10.0, 10.0],
            stuck: true,
            roll_lam: [0.0, 0.0, 0.0],
        }
    }

    #[test]
    fn pack_lays_pairs_then_points() {
        let scene = GpuContactScene::pack(
            &[pair(0, 1, 0, 2), pair(1, 2, 2, 1)],
            &[point(), point(), point()],
        );
        assert_eq!(scene.pairs, 2);
        assert_eq!(scene.points, 3);
        assert_eq!(scene.points_off, 2 * PAIR_WORDS);
        assert_eq!(scene.words.len(), 2 * PAIR_WORDS + 3 * POINT_WORDS);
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
    }

    #[test]
    fn empty_scene_packs_to_nothing() {
        let scene = GpuContactScene::pack(&[], &[]);
        assert_eq!(scene.words.len(), 0);
        assert_eq!(scene.points_off, 0);
        assert_eq!(scene.pairs, 0);
        assert_eq!(scene.points, 0);
    }

    #[test]
    fn pair_without_points_is_legal() {
        let scene = GpuContactScene::pack(&[pair(0, 1, 0, 0)], &[]);
        assert_eq!(scene.points_off, PAIR_WORDS);
        assert_eq!(scene.words[PAIR_POINT_COUNT], 0.0);
        assert_eq!(scene.words.len(), PAIR_WORDS);
    }
}
