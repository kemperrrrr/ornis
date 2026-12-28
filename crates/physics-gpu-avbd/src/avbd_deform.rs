//! CPU colour-ordered reference sweep for the unified AVBD vertex roster
//! (#350).
//!
//! Mirrors `cs_main_multi` + `cs_main_scene_dual` for the ported particle
//! subset: every vertex is a deformable particle (`dof_kind = PARTICLE`),
//! contacts are the packed sphere pairs, elements are membrane, bending, tet
//! and distance records read through the vertex CSR, and no joint records are
//! staged. The sweep runs the same sequence the device encodes: for every
//! solver iteration, the colours in order (vertices ascending inside a
//! colour), then one dual pass over the packed point ranges and element
//! records.
//!
//! A particle row is linear-only, so the reference assembles just the
//! top-left `3×3` the kernel solves and shares [`solve_3x3`] with it; the
//! contact force projection ([`contact_force`]) and every element's
//! gradient/Hessian ([`element_vertex`]) are the same functions the kernel
//! calls.
//! Orientation is never integrated.
//!
//! Anything outside the ported particle subset (a rigid vertex, joint
//! records, an unported element kind, rolling/torsion coefficients) makes the
//! sweep return `None`: it is a reference for the ported path, not a second
//! full solver.

use ornis_gpu_avbd::{
    SCENE_PAIR_A, SCENE_PAIR_B, SCENE_PAIR_POINT_COUNT, SCENE_PAIR_POINT_START, SCENE_PAIR_WORDS,
    SCENE_POINT_WORDS, hessian_lin, solve_3x3,
};

use crate::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};

mod contact;
mod dual;
mod element;
mod frame;

use element::ElementBlock;
use frame::put;

pub use frame::AvbdDeformScene;
#[doc(hidden)]
pub use frame::point_rb_local;

/// Spatial DOF of the full vertex system (the 6×6 the kernel assembles).
const DOF: usize = 6;
/// Linear DOF of a particle (the top-left block).
const LINEAR: usize = 3;
/// Length below which a reduced mass is treated as zero (kernel `VEC_EPS`).
const VEC_EPS: f32 = 1e-9;
/// Boundary between an encoded `false` (`0.0`) and `true` (`1.0`).
const FLAG_BIAS: f32 = 0.5;
/// Words per weighted contact participant entry (#350 M4).
const SIDE_WORDS: usize = ornis_gpu_avbd::SCENE_SIDE_WORDS as usize;
/// Offset of the participant vertex inside an entry.
const SIDE_VERTEX: usize = ornis_gpu_avbd::SCENE_SIDE_VERTEX as usize;
/// Offset of the participant weight inside an entry.
const SIDE_WEIGHT: usize = ornis_gpu_avbd::SCENE_SIDE_WEIGHT as usize;

/// Final state of one reference sweep.
#[derive(Clone, Debug, PartialEq)]
pub struct AvbdDeformReference {
    /// Pose of every vertex after the requested iterations.
    pub poses: Vec<GpuAvbdPose>,
    /// Packed scene words after the dual passes (point multipliers and
    /// penalties live here).
    pub scene_words: Vec<f32>,
}

/// Shared inputs of one reference sweep: the staged vertex records and the
/// scene offsets. Scene words are passed per call because the dual pass
/// mutates them.
struct Sweep<'a> {
    systems: &'a [GpuAvbdMultiSystem],
    points_off: usize,
    elements_off: usize,
    /// Word offset of the weighted contact side list (#350 M4).
    sides_off: usize,
    dt: f32,
}

/// Per-vertex incidence of one staged scene: pair records and element records,
/// both in ascending record order.
struct SceneRanges {
    pairs: Vec<Vec<usize>>,
    elements: Vec<Vec<usize>>,
}

impl Sweep<'_> {
    /// One vertex's primal solve.
    fn solve_vertex(
        &self,
        words: &[f32],
        poses: &mut [GpuAvbdPose],
        pairs: &[usize],
        elements: &[usize],
        vertex: usize,
    ) {
        let system = &self.systems[vertex];
        let linear = hessian_lin(system.mass.inv_mass, self.dt);
        let mut h = [0.0f32; DOF * DOF];
        put(&mut h, 0, 0, linear);
        put(&mut h, 1, 1, linear);
        put(&mut h, 2, 2, linear);
        // A particle carries no angular inertia: the angular block stays zero.
        let pos = poses[vertex].position;
        let inertial = [system.inertial[0], system.inertial[1], system.inertial[2]];
        let mut b = [0.0f32; DOF];
        for (lane, slot) in b.iter_mut().take(LINEAR).enumerate() {
            *slot = linear * (pos[lane] - inertial[lane]);
        }
        for &pair in pairs {
            if let Some(side) = self.pair_side(words, poses, pair, vertex) {
                for point in 0..side.point_count {
                    self.stamp_point(&mut h, &mut b, words, &side, point);
                }
            }
        }
        // Elements stamp after contacts, in the kernel's kind-pass order.
        let mut block = ElementBlock {
            h: &mut h,
            b: &mut b,
            words,
            poses: &*poses,
        };
        self.stamp_elements(&mut block, elements, vertex);
        // Mass-proportional body damping (`pad[1]` of the system record, #628)
        // stamps after elements, exactly where the kernel and CPU sweep put it.
        ornis_gpu_avbd::stamp_particle_damping(
            &mut h,
            &mut b,
            system.pad[1],
            self.dt,
            pos,
            [system.pos0[0], system.pos0[1], system.pos0[2]],
        );
        let mut x = [0.0f32; LINEAR];
        let ok = solve_3x3(&h, &[-b[0], -b[1], -b[2]], &mut x);
        if ok > FLAG_BIAS {
            for (lane, step) in x.iter().enumerate() {
                poses[vertex].position[lane] += step;
            }
        }
    }
}

/// Run the colour-ordered particle sweep on the host.
///
/// `colors` is the per-vertex colour assignment
/// (`GpuAvbdColoring::colors`). Pair ranges are derived from the scene in
/// ascending pair order, exactly the CSR the device reads.
///
/// Returns `None` for a roster outside the ported particle subset: a
/// non-particle vertex, joint records, an unported element kind,
/// rolling/torsion coefficients, or malformed indices.
#[allow(dead_code)]
pub fn avbd_deform_reference_sweep(
    input: AvbdDeformScene<'_>,
    colors: &[usize],
    iters: u32,
    dt: f32,
) -> Option<AvbdDeformReference> {
    let AvbdDeformScene {
        systems,
        poses,
        scene,
        pair_ranges,
    } = input;
    if systems.len() != poses.len() || systems.len() != colors.len() {
        return None;
    }
    let ranges = particle_scene_ranges(systems, scene, pair_ranges)?;
    let color_count = colors.iter().max().map(|max| max + 1)?;
    let sweep = Sweep {
        systems,
        points_off: scene.points_off,
        elements_off: scene.elements_off,
        sides_off: scene.sides_off,
        dt,
    };
    let mut poses = poses.to_vec();
    let mut words = scene.words.clone();
    for _ in 0..iters {
        for color in 0..color_count {
            for (vertex, system) in systems.iter().enumerate() {
                if colors[vertex] != color || system.flags[0] <= FLAG_BIAS {
                    continue;
                }
                sweep.solve_vertex(
                    &words,
                    &mut poses,
                    &ranges.pairs[vertex],
                    &ranges.elements[vertex],
                    vertex,
                );
            }
        }
        for pair in 0..scene.pairs {
            sweep.dual_pair(&mut words, &poses, pair);
        }
    }
    Some(AvbdDeformReference {
        poses,
        scene_words: words,
    })
}

/// One dual pass on the host, mirroring `cs_main_scene_dual` for the ported
/// particle subset. Poses are inputs here, so a dual-only comparison against
/// the device sees no primal divergence.
///
/// Returns the updated packed scene words, or `None` for a roster outside the
/// ported subset (see [`avbd_deform_reference_sweep`]).
#[allow(dead_code)]
pub fn avbd_deform_reference_dual(input: AvbdDeformScene<'_>) -> Option<Vec<f32>> {
    let AvbdDeformScene {
        systems,
        poses,
        scene,
        pair_ranges,
    } = input;
    if systems.len() != poses.len() {
        return None;
    }
    particle_scene_ranges(systems, scene, pair_ranges)?;
    let sweep = Sweep {
        systems,
        points_off: scene.points_off,
        elements_off: scene.elements_off,
        sides_off: scene.sides_off,
        dt: 0.0,
    };
    let mut words = scene.words.clone();
    for pair in 0..scene.pairs {
        sweep.dual_pair(&mut words, poses, pair);
    }
    Some(words)
}

/// Validate the ported particle subset and return each vertex's incident pair
/// and element indices, both in ascending record order.
fn particle_scene_ranges(
    systems: &[GpuAvbdMultiSystem],
    scene: &GpuContactScene,
    pair_ranges: Option<&[(u32, u32)]>,
) -> Option<SceneRanges> {
    if scene.joints != 0 {
        return None;
    }
    // A rigid vertex is only a read-only neighbour (static pole, floor): it
    // must never be solved by this particle reference.
    if systems
        .iter()
        .any(|system| !system.is_particle() && system.flags[0] > FLAG_BIAS)
    {
        return None;
    }
    Some(SceneRanges {
        pairs: match pair_ranges {
            Some(ranges) if ranges.len() == systems.len() => ranges
                .iter()
                .map(|&(start, count)| (start..start + count).map(|pair| pair as usize).collect())
                .collect(),
            Some(_) => return None,
            None => derived_pair_ranges(systems, scene)?,
        },
        elements: element::element_ranges(systems, scene)?,
    })
}

/// Incident pair records per vertex derived from the pair endpoints, in
/// ascending record order.
fn derived_pair_ranges(
    systems: &[GpuAvbdMultiSystem],
    scene: &GpuContactScene,
) -> Option<Vec<Vec<usize>>> {
    let mut ranges = vec![Vec::new(); systems.len()];
    let mut owners: Vec<u32> = Vec::new();
    // Weighted contacts own one record copy per participant; the copies are
    // identical, so assigning them round-robin to the sorted participants
    // reproduces the engine's one-copy-per-participant incidence.
    let mut copies: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for pair in 0..scene.pairs {
        let base = pair * SCENE_PAIR_WORDS as usize;
        let exact = |offset: usize| {
            scene
                .words
                .get(base + offset)
                .copied()
                .and_then(super::avbd_scene::exact_u32)
        };
        let a = exact(SCENE_PAIR_A as usize)? as usize;
        let b = exact(SCENE_PAIR_B as usize)? as usize;
        let point_start = exact(SCENE_PAIR_POINT_START as usize)?;
        let point_count = exact(SCENE_PAIR_POINT_COUNT as usize)? as usize;
        if a >= systems.len() || b >= systems.len() {
            return None;
        }
        let points_end = (point_start as usize).checked_add(point_count)?;
        let region_end = points_end
            .checked_mul(SCENE_POINT_WORDS as usize)?
            .checked_add(scene.points_off)?;
        if region_end > scene.words.len() {
            return None;
        }
        if scene.words[base + ornis_gpu_avbd::SCENE_PAIR_MU_ROLL as usize] != 0.0
            || scene.words[base + ornis_gpu_avbd::SCENE_PAIR_MU_SPIN as usize] != 0.0
        {
            return None;
        }
        owners.clear();
        for (start_offset, count_offset) in [
            (
                ornis_gpu_avbd::SCENE_PAIR_SIDE_A,
                ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT,
            ),
            (
                ornis_gpu_avbd::SCENE_PAIR_SIDE_B,
                ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT,
            ),
        ] {
            let count = exact(count_offset as usize)?;
            let start = exact(start_offset as usize)?;
            for entry in 0..count {
                let word = scene.sides_off + (start + entry) as usize * SIDE_WORDS;
                let vertex = super::avbd_scene::exact_u32(*scene.words.get(word + SIDE_VERTEX)?)?;
                if vertex as usize >= systems.len() {
                    return None;
                }
                owners.push(vertex);
            }
        }
        let a_count = exact(ornis_gpu_avbd::SCENE_PAIR_SIDE_A_COUNT as usize)?;
        let b_count = exact(ornis_gpu_avbd::SCENE_PAIR_SIDE_B_COUNT as usize)?;
        if a_count + b_count > 0 && b_count == 0 {
            // Weighted pair with a rigid side B: the rigid body (`b`) is not in
            // the particle side list but owns its own pair record copy (#629).
            owners.push(b as u32);
        }
        if !owners.is_empty() {
            owners.sort_unstable();
            owners.dedup();
            let seen = copies.entry(point_start).or_insert(0);
            let owner = *owners.get(*seen % owners.len())?;
            *seen += 1;
            ranges[owner as usize].push(pair);
            continue;
        }
        ranges[a].push(pair);
        ranges[b].push(pair);
    }
    Some(ranges)
}
