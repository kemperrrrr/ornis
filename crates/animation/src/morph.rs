//! Morph targets (blend shapes): per-vertex deltas, weight tracks, and the
//! CPU reference application shared by the GPU path and the CPU fallback.
//!
//! A morph target stores per-vertex *deltas* relative to the base mesh
//! (glTF 2.0 `mesh.primitives[].targets[]` semantics): `POSITION` deltas are
//! always present, `NORMAL` / `TANGENT` deltas are optional (absent lanes
//! contribute nothing). Application order is **morphs before skinning**
//! (issue #153): morph the bind pose, then blend skinning over the result.
//!
//! The pure [`apply_morphs`] / [`apply_morphs_full`] functions are the CPU
//! reference; the GPU vertex stage and the `SkinnedDraw::Cpu` fallback both
//! match it. At most [`MAX_ACTIVE_MORPHS`] targets are applied per mesh:
//! targets are ranked **top-N by weight** (weight value, descending; ties by
//! target index ascending; exactly-zero weights drop out) and the rest are
//! clamped away. Both the CPU reference and the GPU staging use
//! [`select_active_morphs`], so results agree within float tolerance.

/// Maximum number of active morph targets applied per mesh ("top-N by weight").
///
/// Also the per-instance weight capacity uploaded to the GPU. Matches the
/// glTF-safe budget called out in the issue (e.g. 8) and stays well inside
/// WebGPU storage-buffer limits.
pub const MAX_ACTIVE_MORPHS: usize = 8;

/// Length below which a normal collapses; a degenerate result keeps the
/// base (un-morphed) normal rather than emitting NaN.
const NORMAL_EPSILON: f32 = 1e-12;

/// Weight magnitude below which a target contributes nothing and is dropped
/// from the active set.
const WEIGHT_EPSILON: f32 = 1e-9;

/// One morph target ("blend shape"): per-vertex deltas relative to the base
/// mesh. `positions` has one entry per base vertex; `normals` / `tangents`
/// are optional (`None`, or short, contributes nothing for missing vertices).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MorphTarget {
    /// Per-vertex position delta (same length as the base positions).
    pub positions: Vec<[f32; 3]>,
    /// Optional per-vertex normal delta.
    pub normals: Option<Vec<[f32; 3]>>,
    /// Optional per-vertex tangent delta.
    pub tangents: Option<Vec<[f32; 3]>>,
    /// Target name (glTF `mesh.extras.targetNames`, diagnostics only).
    pub name: Option<String>,
}

impl MorphTarget {
    /// Builds a target with position deltas only.
    pub fn positions(positions: Vec<[f32; 3]>) -> Self {
        Self {
            positions,
            normals: None,
            tangents: None,
            name: None,
        }
    }
}

/// Per-entity morph targets (one entry per target, in glTF order).
///
/// Cold-lane component: targets are per-vertex delta arrays, read once per
/// frame by render extraction and never written after import. Weights live
/// separately in [`MorphWeights`], so animation writes a small hot vector while
/// the deltas stay put. Absent means "this mesh has no morph targets" — the
/// renderer then binds the base rows and records no pre-pass.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MorphTargets {
    /// Per-vertex deltas, in target order; weights index this list.
    pub targets: Vec<MorphTarget>,
}

impl MorphTargets {
    /// Builds the component from the imported target list.
    pub fn new(targets: Vec<MorphTarget>) -> Self {
        Self { targets }
    }

    /// Number of targets.
    pub fn len(&self) -> usize {
        self.targets.len()
    }

    /// Whether the mesh carries no targets.
    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }
}

/// Per-entity morph weights (one per target; missing entries read as `0`).
///
/// Hot-lane component. Morphs are applied before skinning. Values are not
/// clamped to `[0, 1]` (glTF allows overshoot); only the *number* of active
/// targets is clamped ([`MAX_ACTIVE_MORPHS`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MorphWeights {
    /// Weight per morph target, in target order.
    pub weights: Vec<f32>,
}

impl MorphWeights {
    /// Builds a component from a weight list.
    pub fn new(weights: Vec<f32>) -> Self {
        Self { weights }
    }

    /// Weight at `index`, `0` when out of range.
    pub fn get(&self, index: usize) -> f32 {
        self.weights.get(index).copied().unwrap_or(0.0)
    }

    /// Number of targets addressed.
    pub fn len(&self) -> usize {
        self.weights.len()
    }

    /// Whether no targets are addressed.
    pub fn is_empty(&self) -> bool {
        self.weights.is_empty()
    }
}

/// Result of applying morphs: morphed positions, normals and tangents.
///
/// Normals and tangents are renormalized to unit length; a degenerate
/// (zero-length) result falls back to the base direction. With all-zero
/// weights the output equals the base bit-for-bit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MorphOutput {
    /// Morphed positions.
    pub positions: Vec<[f32; 3]>,
    /// Morphed, renormalized normals.
    pub normals: Vec<[f32; 3]>,
    /// Morphed, renormalized tangents (base tangents are `[1,0,0]` when
    /// unknown — renderers recompute anyway).
    pub tangents: Vec<[f32; 3]>,
}

/// Selects the active morph targets: top-`max_active` by weight.
///
/// Ordering: weight **descending**; ties broken by target **index
/// ascending**; exactly-zero (and non-finite) weights are dropped. `weights`
/// may be shorter than the target list (missing = `0`) or longer (extra
/// entries ignored). `max_active` clamps the count. The returned list is
/// `(target_index, weight)`, in application order.
pub fn select_active_morphs(weights: &[f32], max_active: usize) -> Vec<(usize, f32)> {
    let mut active: Vec<(usize, f32)> = weights
        .iter()
        .enumerate()
        .filter(|(_, w)| w.is_finite() && w.abs() > WEIGHT_EPSILON)
        .map(|(index, w)| (index, *w))
        .collect();
    // Stable ordering: weight descending, index ascending on ties. `total_cmp`
    // keeps NaN out (filtered above) and orders -0.0 consistently.
    active.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    active.truncate(max_active);
    active
}

/// CPU reference application of morph targets (pure function).
///
/// `base_positions` / `base_normals` are the base mesh; `targets` the morph
/// targets; `weights` per-target weights. Returns morphed
/// `(positions, normals)`. Weight `0` yields the base mesh **bit-for-bit**;
/// weight `1` yields base + delta; linear in each weight; at most
/// [`MAX_ACTIVE_MORPHS`] active targets ([`select_active_morphs`]); output
/// normals are renormalized. Missing per-vertex delta entries read as `0`.
///
/// Morphs apply **before skinning**: feed the result into `skin_vertices`.
pub fn apply_morphs(
    base_positions: &[[f32; 3]],
    base_normals: &[[f32; 3]],
    targets: &[MorphTarget],
    weights: &[f32],
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let out = apply_morphs_full(base_positions, base_normals, None, targets, weights);
    (out.positions, out.normals)
}

/// Full CPU reference application including tangent deltas.
///
/// Same rules as [`apply_morphs`]; `base_tangents` defaults to `[1,0,0]`
/// per vertex when `None`. Returns [`MorphOutput`].
pub fn apply_morphs_full(
    base_positions: &[[f32; 3]],
    base_normals: &[[f32; 3]],
    base_tangents: Option<&[[f32; 3]]>,
    targets: &[MorphTarget],
    weights: &[f32],
) -> MorphOutput {
    let vertex_count = base_positions.len();
    let mut positions = base_positions.to_vec();
    let mut normals = base_normals.to_vec();
    let mut tangents: Vec<[f32; 3]> = match base_tangents {
        Some(t) => t.to_vec(),
        None => vec![[1.0, 0.0, 0.0]; vertex_count],
    };
    // Normalize base tangents length to vertex count.
    tangents.resize(vertex_count, [1.0, 0.0, 0.0]);
    if normals.len() < vertex_count {
        normals.resize(vertex_count, [0.0, 1.0, 0.0]);
    }

    let active = select_active_morphs(weights, MAX_ACTIVE_MORPHS);
    // No active targets: return base verbatim (bit-for-bit).
    if active.is_empty() {
        return MorphOutput {
            positions,
            normals,
            tangents,
        };
    }

    let base_normals_snapshot = normals.clone();
    let base_tangents_snapshot = tangents.clone();
    for (index, weight) in &active {
        let Some(target) = targets.get(*index) else {
            continue;
        };
        for v in 0..vertex_count {
            let pd = target.positions.get(v).copied().unwrap_or([0.0; 3]);
            positions[v][0] += weight * pd[0];
            positions[v][1] += weight * pd[1];
            positions[v][2] += weight * pd[2];
            if let Some(nd) = target.normals.as_ref().and_then(|n| n.get(v)).copied() {
                normals[v][0] += weight * nd[0];
                normals[v][1] += weight * nd[1];
                normals[v][2] += weight * nd[2];
            }
            if let Some(td) = target.tangents.as_ref().and_then(|t| t.get(v)).copied() {
                tangents[v][0] += weight * td[0];
                tangents[v][1] += weight * td[1];
                tangents[v][2] += weight * td[2];
            }
        }
    }

    for v in 0..vertex_count {
        normals[v] = renormalize_or(normals[v], base_normals_snapshot[v]);
        tangents[v] = renormalize_or(tangents[v], base_tangents_snapshot[v]);
    }

    MorphOutput {
        positions,
        normals,
        tangents,
    }
}

/// Normalizes `v` to unit length; returns `fallback` when `v` is
/// degenerate (near-zero or non-finite).
fn renormalize_or(v: [f32; 3], fallback: [f32; 3]) -> [f32; 3] {
    let len2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if len2.is_finite() && len2 > NORMAL_EPSILON {
        let inv = len2.sqrt().recip();
        [v[0] * inv, v[1] * inv, v[2] * inv]
    } else {
        fallback
    }
}

/// One-sided blend of two morph-weight vectors: `a + t·(b − a)` per target.
///
/// `len` output length (the target count); missing entries read as `0`.
/// `t` is clamped to `[0, 1]`. Used for player-weight blending of a sampled
/// morph track against rest weights (Godot-style `rest + w·(pose − rest)`).
pub fn blend_morph_weights(a: &[f32], b: &[f32], t: f32, len: usize) -> Vec<f32> {
    let t = t.clamp(0.0, 1.0);
    let at = |s: &[f32], i: usize| s.get(i).copied().unwrap_or(0.0);
    (0..len)
        .map(|i| {
            let a = at(a, i);
            let b = at(b, i);
            a + t * (b - a)
        })
        .collect()
}

/// Samples a morph-weight track at clip time `t`.
///
/// Empty track returns `None` (channel absent). Otherwise output length is
/// `num_targets`, missing per-key entries read as `0`, interpolation follows
/// the track ([`crate::Interpolation`]: `Linear` per-component lerp, `Step`
/// hold-previous, `Cubic` per-component Hermite), clamped to end keys.
pub fn sample_morph_weights(
    track: &crate::KeyTrack<Vec<f32>>,
    t: f32,
    num_targets: usize,
) -> Option<Vec<f32>> {
    let mut sampled = track.sample(t)?;
    sampled.resize(num_targets, 0.0);
    Some(sampled)
}

/// Morph-weight animation sampler (system name `morph_sample`).
///
/// Reads object [`crate::AnimPlayer`]s on entities with morph tracks
/// ([`crate::AnimTrack::morph_weights`]) and publishes blended
/// [`MorphWeights`]. Blending is Godot-style `rest + w·(pose − rest)`:
/// `rest` is [`crate::AnimTrack::rest_morph_weights`] (glTF `mesh.weights`),
/// `w` is the player's `weight`. Tracks with an empty `morph_weights` leave
/// the component untouched. Applied **before** skinning (`skel_skin_cpu`,
/// render extraction read morphed geometry).
#[derive(Debug, Clone, Copy, Default)]
pub struct MorphSampleSystem;

impl MorphSampleSystem {
    /// Creates the morph-weight sampler.
    pub fn new() -> Self {
        Self
    }
}

impl ornis_core::System for MorphSampleSystem {
    fn name(&self) -> &'static str {
        "morph_sample"
    }

    fn access(&self) -> ornis_core::SystemAccess {
        ornis_core::SystemAccess::new()
            .reads::<ornis_core::SmartStore>()
            .reads_lane::<crate::AnimClip>()
            .reads_lane::<crate::AnimPlayer>()
            .writes_lane::<MorphWeights>()
    }

    fn run(&self, resources: &ornis_core::Resources) {
        run_morph_sample(resources);
    }
}

/// [`MorphSampleSystem`] body: sample every morph track, publish `MorphWeights`.
pub fn run_morph_sample(resources: &ornis_core::Resources) {
    let Some(store) = resources.get::<ornis_core::SmartStore>() else {
        return;
    };
    let Some(clips) = store.read_cold_lane::<crate::AnimClip>() else {
        return;
    };
    let Some(players) = store.read_lane::<crate::AnimPlayer>() else {
        return;
    };
    // Collect first; never hold read + write guards together.
    let mut writes: Vec<(ornis_core::Entity, MorphWeights)> = Vec::new();
    for (&entity, player) in players.entities.iter().zip(&players.data) {
        if !player.playing {
            continue;
        }
        let Some(clip) = clips.get(player.clip.0) else {
            continue;
        };
        let Some(track) = track_of_pub(clip, entity) else {
            continue;
        };
        if track.morph_weights.keys.is_empty() {
            continue;
        }
        let num_targets = track.rest_morph_weights.len().max(
            track
                .morph_weights
                .keys
                .iter()
                .map(|k| k.value.len())
                .max()
                .unwrap_or(0),
        );
        let Some(sampled) = sample_morph_weights(&track.morph_weights, player.time, num_targets)
        else {
            continue;
        };
        let blended = blend_morph_weights(
            &track.rest_morph_weights,
            &sampled,
            player.weight,
            num_targets,
        );
        writes.push((entity, MorphWeights::new(blended)));
    }
    if writes.is_empty() {
        return;
    }
    let Some(mut lane) = store.write_lane::<MorphWeights>() else {
        return;
    };
    for (entity, weights) in writes {
        match lane.get_mut(entity) {
            Some(slot) => *slot = weights,
            None => lane.insert(entity, weights),
        }
    }
}

/// First track for `entity`.
fn track_of_pub(clip: &crate::AnimClip, entity: ornis_core::Entity) -> Option<&crate::AnimTrack> {
    clip.tracks.iter().find(|track| track.entity == entity)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
        (
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0.0, 0.0, 1.0]; 3],
        )
    }

    fn delta_target(d: [f32; 3]) -> MorphTarget {
        MorphTarget::positions(vec![d; 3])
    }

    #[test]
    fn weight_zero_is_base_bit_for_bit() {
        let (p, n) = base();
        let targets = vec![delta_target([5.0, -3.0, 2.0])];
        let (mp, mn) = apply_morphs(&p, &n, &targets, &[0.0]);
        assert_eq!(mp, p);
        assert_eq!(mn, n);
        for (a, b) in mp.iter().zip(p.iter()) {
            for k in 0..3 {
                assert_eq!(a[k].to_bits(), b[k].to_bits());
            }
        }
    }

    #[test]
    fn no_targets_is_base_bit_for_bit() {
        let (p, n) = base();
        let (mp, mn) = apply_morphs(&p, &n, &[], &[1.0, 1.0]);
        assert_eq!(mp, p);
        assert_eq!(mn, n);
    }

    #[test]
    fn weight_one_is_base_plus_delta() {
        let (p, n) = base();
        let d = [0.25, 0.5, -0.75];
        let targets = vec![delta_target(d)];
        let (mp, _) = apply_morphs(&p, &n, &targets, &[1.0]);
        for (morphed, base) in mp.iter().zip(p.iter()) {
            for k in 0..3 {
                assert!((morphed[k] - (base[k] + d[k])).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn linearity_in_weights_and_targets() {
        let (p, n) = base();
        let a = delta_target([1.0, 0.0, 0.0]);
        let b = delta_target([0.0, 1.0, 0.0]);
        let (half, _) = apply_morphs(&p, &n, std::slice::from_ref(&a), &[0.5]);
        let (full, _) = apply_morphs(&p, &n, std::slice::from_ref(&a), &[1.0]);
        for v in 0..3 {
            assert!((half[v][0] - (p[v][0] + 0.5)).abs() < 1e-6);
            assert!((full[v][0] - (p[v][0] + 1.0)).abs() < 1e-6);
        }
        let both = apply_morphs(&p, &n, &[a.clone(), b.clone()], &[1.0, 1.0]).0;
        let a_only = apply_morphs(&p, &n, std::slice::from_ref(&a), &[1.0]).0;
        let b_only = apply_morphs(&p, &n, std::slice::from_ref(&b), &[1.0]).0;
        for v in 0..3 {
            for k in 0..3 {
                let expect = a_only[v][k] + b_only[v][k] - p[v][k];
                assert!((both[v][k] - expect).abs() < 1e-5, "v{v} k{k}");
            }
        }
    }

    #[test]
    fn normals_are_renormalized() {
        let p = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let n = vec![[0.0, 0.0, 1.0]; 3];
        let target = MorphTarget {
            positions: vec![[0.0; 3]; 3],
            normals: Some(vec![[1.0, 0.0, 0.0]; 3]),
            tangents: None,
            name: None,
        };
        let (_, mn) = apply_morphs(&p, &n, &[target], &[1.0]);
        for normal in &mn {
            let len =
                (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            assert!(
                (len - 1.0).abs() < 1e-5,
                "normal not unit: {normal:?} len={len}"
            );
            // base z=1 + delta x=1 -> (1,0,1) renormalized
            assert!((normal[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
            assert!((normal[2] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        }
    }

    #[test]
    fn degenerate_normal_falls_back_to_base() {
        let p = vec![[0.0; 3]; 1];
        let n = vec![[0.0, 0.0, 1.0]];
        let target = MorphTarget {
            positions: vec![[0.0; 3]],
            normals: Some(vec![[0.0, 0.0, -1.0]]),
            tangents: None,
            name: None,
        };
        let (_, mn) = apply_morphs(&p, &n, &[target], &[1.0]);
        assert_eq!(mn[0], [0.0, 0.0, 1.0]);
    }

    #[test]
    fn clamps_number_of_active_targets() {
        let (p, n) = base();
        let extra = MAX_ACTIVE_MORPHS + 5;
        let targets: Vec<MorphTarget> = (0..extra).map(|_| delta_target([1.0, 0.0, 0.0])).collect();
        let weights = vec![1.0f32; extra];
        let (mp, _) = apply_morphs(&p, &n, &targets, &weights);
        for v in 0..3 {
            assert!((mp[v][0] - (p[v][0] + MAX_ACTIVE_MORPHS as f32)).abs() < 1e-4);
        }
        let active = select_active_morphs(&weights, MAX_ACTIVE_MORPHS);
        assert_eq!(active.len(), MAX_ACTIVE_MORPHS);
    }

    #[test]
    fn top_n_by_weight_drops_lowest() {
        let mut weights = vec![0.001f32; MAX_ACTIVE_MORPHS + 4];
        weights[0] = 1.0;
        let active = select_active_morphs(&weights, MAX_ACTIVE_MORPHS);
        assert_eq!(active.len(), MAX_ACTIVE_MORPHS);
        assert_eq!(active[0].0, 0, "highest weight first");
        assert!((active[0].1 - 1.0).abs() < 1e-9);
        let active = select_active_morphs(&[0.0, 1.0, 0.0], MAX_ACTIVE_MORPHS);
        assert_eq!(active, vec![(1usize, 1.0f32)]);
    }

    #[test]
    fn morph_before_skinning_matches_reference() {
        let p = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let n = vec![[0.0, 0.0, 1.0]; 3];
        let targets = vec![delta_target([0.0, 0.0, 0.5])];
        let (mp, mn) = apply_morphs(&p, &n, &targets, &[1.0]);
        let joints = vec![[0u16, 0, 0, 0]; 3];
        let weights = vec![[1.0f32, 0.0, 0.0, 0.0]; 3];
        let identity = vec![glam::Mat4::IDENTITY];
        let (skinned_p, _) = crate::skin_vertices(&identity, &joints, &weights, &mp, &mn);
        assert_eq!(skinned_p, mp);
    }

    #[test]
    fn morph_track_sampling_linear_step_cubic() {
        use crate::{Interpolation, Key, KeyTrack};
        let track = KeyTrack::<Vec<f32>>::linear(vec![
            Key {
                time: 0.0,
                value: vec![0.0, 1.0],
            },
            Key {
                time: 1.0,
                value: vec![1.0, 0.0],
            },
        ]);
        let s = sample_morph_weights(&track, 0.5, 2).unwrap();
        assert!((s[0] - 0.5).abs() < 1e-6 && (s[1] - 0.5).abs() < 1e-6);
        assert_eq!(
            sample_morph_weights(&track, -1.0, 2).unwrap(),
            vec![0.0, 1.0]
        );
        assert_eq!(
            sample_morph_weights(&track, 2.0, 2).unwrap(),
            vec![1.0, 0.0]
        );
        let s = sample_morph_weights(&track, 1.0, 4).unwrap();
        assert_eq!(s, vec![1.0, 0.0, 0.0, 0.0]);
        let stepped = KeyTrack::<Vec<f32>>::stepped(track.keys.clone());
        assert_eq!(
            sample_morph_weights(&stepped, 0.5, 2).unwrap(),
            vec![0.0, 1.0]
        );
        let cubic = KeyTrack::<Vec<f32>> {
            keys: track.keys.clone(),
            interpolation: Interpolation::Cubic {
                in_tangents: vec![vec![0.0; 2]; 2],
                out_tangents: vec![vec![0.0; 2]; 2],
            },
        };
        assert!((sample_morph_weights(&cubic, 1.0, 2).unwrap()[0] - 1.0).abs() < 1e-6);
        assert!(sample_morph_weights(&KeyTrack::<Vec<f32>>::linear(vec![]), 0.0, 2).is_none());
    }

    #[test]
    fn blend_morph_weights_lerps_and_clamps() {
        let a = vec![0.0, 1.0];
        let b = vec![1.0, 0.0];
        assert_eq!(blend_morph_weights(&a, &b, 0.0, 2), vec![0.0, 1.0]);
        assert_eq!(blend_morph_weights(&a, &b, 1.0, 2), vec![1.0, 0.0]);
        assert_eq!(blend_morph_weights(&a, &b, 0.5, 2), vec![0.5, 0.5]);
        assert_eq!(blend_morph_weights(&a, &b, 2.0, 2), vec![1.0, 0.0]);
        assert_eq!(blend_morph_weights(&a, &b, 0.5, 3), vec![0.5, 0.5, 0.0]);
    }
}
