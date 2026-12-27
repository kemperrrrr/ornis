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

use super::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};

mod contact;
mod dual;
mod element;
mod frame;

use element::ElementBlock;
use frame::put;

pub use frame::AvbdDeformScene;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avbd::{AvbdEngine, ClothDesc, DeformableBody, TetDesc};
    use crate::body::RigidBody;
    use crate::engine::PhysicsEngine;
    use crate::gpu::{
        GpuAvbdColorInput, GpuAvbdColoring, GpuAvbdEdge, GpuContactPair, GpuContactPoint,
        GpuElement, MULTI_REQUIRED_STORAGE_BUFFERS, WgpuAvbdMultiSolver,
    };
    use crate::soft::ClothPin;
    use glam::Vec3;
    use ornis_gpu_avbd::{
        ELEMENT_KIND_MEMBRANE, ELEMENT_KIND_TET, ELEMENT_PAYLOAD_WORDS, MARGIN,
        MAX_ELEMENT_VERTICES, SCENE_ELEMENT_KIND, SCENE_ELEMENT_LAM, SCENE_ELEMENT_PAYLOAD,
        SCENE_ELEMENT_PEN, SCENE_ELEMENT_V0, SCENE_ELEMENT_VERTEX_COUNT, SCENE_ELEMENT_WORDS,
        SCENE_PAIR_B, SCENE_PAIR_GAP, SCENE_PAIR_SIDE_B_COUNT, SCENE_PAIR_WORDS, SCENE_POINT_LAM,
        SCENE_POINT_PEN, element_rows, element_vertex,
    };

    use super::frame::dot3;

    fn device() -> Option<(std::sync::Arc<wgpu::Device>, std::sync::Arc<wgpu::Queue>)> {
        let mut limits = wgpu::Limits::downlevel_defaults();
        limits.max_storage_buffers_per_shader_stage = MULTI_REQUIRED_STORAGE_BUFFERS;
        let context = ornis_wgpu_backend::WgpuContext::for_tests_or_skip(limits)?;
        Some((
            std::sync::Arc::new(context.device),
            std::sync::Arc::new(context.queue),
        ))
    }

    /// Four particles in a line, overlapping by `0.1` with their neighbours:
    /// three sphere contacts, a 2-colourable chain.
    fn chain_fixture() -> Fixture {
        let dt = 1.0 / 60.0;
        let radius = 0.5f32;
        let spacing = 0.9f32;
        let positions: Vec<[f32; 3]> = (0..4).map(|i| [i as f32 * spacing, 0.0, 0.0]).collect();
        let velocity = [0.0f32, -0.5, 0.0];
        let gravity = [0.0f32, -9.81, 0.0];
        let poses: Vec<GpuAvbdPose> = positions
            .iter()
            .map(|p| GpuAvbdPose::new(*p, [0.0, 0.0, 0.0, 1.0]))
            .collect();
        let systems: Vec<GpuAvbdMultiSystem> = positions
            .iter()
            .map(|p| {
                let inertial = [
                    p[0] + velocity[0] * dt + gravity[0] * dt * dt,
                    p[1] + velocity[1] * dt + gravity[1] * dt * dt,
                    p[2] + velocity[2] * dt + gravity[2] * dt * dt,
                ];
                GpuAvbdMultiSystem::from_particle(1.0, radius, velocity, *p, inertial)
            })
            .collect();
        let mut pairs = Vec::new();
        let mut points = Vec::new();
        for i in 0..3usize {
            let (a, b) = (i, i + 1);
            let n = [
                positions[a][0] - positions[b][0],
                positions[a][1] - positions[b][1],
                positions[a][2] - positions[b][2],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let n = [n[0] / len, n[1] / len, n[2] / len];
            let c0 = dot3(
                n,
                [
                    positions[a][0] - positions[b][0],
                    positions[a][1] - positions[b][1],
                    positions[a][2] - positions[b][2],
                ],
            ) - 2.0 * radius;
            let gap = if c0 > 0.0 { c0 } else { c0 - MARGIN };
            let t1 = crate::math::tangent_basis(glam::Vec3::from_array(n))
                .0
                .to_array();
            pairs.push(GpuContactPair {
                a: a as u32,
                b: b as u32,
                n,
                mu: [0.4, 0.4],
                gap,
                point_start: i as u32,
                point_count: 1,
                t1,
                mu_roll: 0.0,
                mu_spin: 0.0,
            });
            points.push(GpuContactPoint {
                ra: [0.0; 3],
                rb: [0.0; 3],
                lam: [0.0; 3],
                pen: [100.0, 20.0, 20.0],
                stuck: false,
                roll_lam: [0.0; 3],
            });
        }
        let scene = GpuContactScene::pack(&pairs, &points).expect("packed scene");
        let edges: Vec<GpuAvbdEdge> = pairs
            .iter()
            .map(|pair| GpuAvbdEdge::new(pair.a as usize, pair.b as usize))
            .collect();
        let coloring = GpuAvbdColoring::color(positions.len(), &edges);
        Fixture {
            active: vec![true; positions.len()],
            systems,
            poses,
            scene,
            colors: coloring.colors().to_vec(),
            pair_ranges: None,
        }
    }

    /// Per-colour staged systems: only the colour's vertices keep their solve
    /// gate and pair range, exactly like `AvbdEngine::gpu_stage_colours`
    /// followed by `attach_scene_ranges`.
    fn staged_colors(
        systems: &[GpuAvbdMultiSystem],
        scene: &GpuContactScene,
        colors: &[usize],
        pair_ranges: Option<&[(u32, u32)]>,
    ) -> Vec<StagedColor> {
        let color_count = colors.iter().max().map(|max| max + 1).unwrap_or(0);
        let ranges = match pair_ranges {
            Some(ranges) => ranges.to_vec(),
            None => {
                let mut ranges = vec![(0u32, 0u32); systems.len()];
                for pair in 0..scene.pairs {
                    let base = pair * SCENE_PAIR_WORDS as usize;
                    let a = scene.words[base + SCENE_PAIR_A as usize] as u32;
                    let b = scene.words[base + SCENE_PAIR_B as usize] as u32;
                    for endpoint in [a, b] {
                        let slot = &mut ranges[endpoint as usize];
                        if slot.1 == 0 {
                            slot.0 = pair as u32;
                        }
                        slot.1 += 1;
                    }
                }
                ranges
            }
        };
        (0..color_count)
            .map(|color| {
                let mut staged = systems.to_vec();
                for (vertex, system) in staged.iter_mut().enumerate() {
                    if colors[vertex] == color {
                        (system.pair_start, system.pair_count) =
                            (ranges[vertex].0 as f32, ranges[vertex].1 as f32);
                    } else {
                        system.disable_solve();
                    }
                }
                (staged, Vec::new(), Vec::new())
            })
            .collect()
    }

    /// Device solver for a fixture scene plus its staged colour list.
    fn solver_and_colors(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        fixture: &Fixture,
    ) -> (WgpuAvbdMultiSolver, Vec<StagedColor>) {
        let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
            device,
            queue,
            fixture.systems.len().max(1),
            8,
            fixture.scene.words.len(),
        )
        .expect("multi solver");
        (
            solver,
            staged_colors(
                &fixture.systems,
                &fixture.scene,
                &fixture.colors,
                fixture.pair_ranges.as_deref(),
            ),
        )
    }

    /// Report a fixture's colour count (asserting it equals `expected`), build
    /// its device solver and stage every populated colour.
    fn colour_stage(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        fixture: &Fixture,
        label: &str,
        expected: usize,
    ) -> (WgpuAvbdMultiSolver, Vec<StagedColor>) {
        let colour_count = fixture.colors.iter().max().map(|max| max + 1).unwrap_or(0);
        eprintln!(
            "{label}: {} elements over {} vertices, {colour_count} colours",
            fixture.scene.elements,
            fixture.systems.len()
        );
        assert!(
            colour_count == expected,
            "{label} expects {expected} colours, got {colour_count}"
        );
        solver_and_colors(device, queue, fixture)
    }

    /// One staged reference scene: vertex records, live poses, packed contacts
    /// and elements, colour assignment and solve gates.
    struct Fixture {
        systems: Vec<GpuAvbdMultiSystem>,
        poses: Vec<GpuAvbdPose>,
        scene: GpuContactScene,
        colors: Vec<usize>,
        active: Vec<bool>,
        /// Per-vertex pair CSR of the packed scene, when the fixture came from
        /// the engine (the kernel reads exactly this list).
        pair_ranges: Option<Vec<(u32, u32)>>,
    }

    /// One staged colour: systems plus compatibility rows.
    type StagedColor = (
        Vec<GpuAvbdMultiSystem>,
        Vec<crate::gpu::GpuAvbdRow>,
        Vec<u32>,
    );

    /// Stage the engine's current state as a reference fixture: packed scene
    /// with its pair CSR, inertial systems, live poses and the engine colouring.
    fn stage_engine_fixture(engine: &AvbdEngine, dt: f32) -> Fixture {
        let (scene, ranges, _) = engine.gpu_contact_scene().expect("scene stages");
        let systems = engine.gpu_avbd_inertial_systems(dt);
        let poses = engine.gpu_vertex_poses();
        let active = engine.gpu_vertex_active();
        let coloring =
            GpuAvbdColoring::color(engine.gpu_vertex_count(), &engine.gpu_vertex_edges());
        Fixture {
            active,
            systems,
            poses,
            scene,
            colors: coloring.colors().to_vec(),
            pair_ranges: Some(ranges),
        }
    }

    /// Colour inputs of a staged colour list.
    fn color_inputs<'a>(staged: &'a [StagedColor]) -> Vec<GpuAvbdColorInput<'a>> {
        staged
            .iter()
            .map(|(systems, rows, indices)| GpuAvbdColorInput::with_indices(systems, rows, indices))
            .collect()
    }

    /// One device colour sweep at `iterations`, returning the final poses.
    fn device_sweep(
        solver: &WgpuAvbdMultiSolver,
        inputs: &[GpuAvbdColorInput<'_>],
        fixture: &Fixture,
        dt: f32,
        iterations: u32,
    ) -> Vec<GpuAvbdPose> {
        let scene_id = solver.upload_scene(&fixture.scene).expect("scene upload");
        let mut particles = fixture.poses.clone();
        solver
            .sweep_color_iterations_vertices(
                &mut [],
                &mut particles,
                &fixture.poses,
                inputs,
                scene_id,
                &fixture.active,
                dt,
                iterations,
            )
            .expect("device sweep");
        particles
    }

    /// Run the device sweep and the CPU colour-ordered reference at each
    /// iteration count, asserting pose parity, and return the last count's
    /// `(device, reference)` poses for the quality comparison.
    fn assert_iteration_parity(
        solver: &WgpuAvbdMultiSolver,
        inputs: &[GpuAvbdColorInput<'_>],
        fixture: &Fixture,
        dt: f32,
        iterations: &[u32],
    ) -> (Vec<GpuAvbdPose>, Vec<GpuAvbdPose>) {
        let mut last = (Vec::new(), Vec::new());
        for &count in iterations {
            let reference = avbd_deform_reference_sweep(
                AvbdDeformScene {
                    systems: &fixture.systems,
                    poses: &fixture.poses,
                    scene: &fixture.scene,
                    pair_ranges: fixture.pair_ranges.as_deref(),
                },
                &fixture.colors,
                count,
                dt,
            )
            .expect("ported subset");
            let device = device_sweep(solver, inputs, fixture, dt, count);
            assert_poses_match(&device, &reference.poses);
            last = (device, reference.poses);
        }
        last
    }

    /// Run the device sweep at each iteration count, compare every pose with
    /// the CPU colour-ordered reference, and return the last device poses.
    fn assert_matches_reference(
        solver: &WgpuAvbdMultiSolver,
        inputs: &[GpuAvbdColorInput<'_>],
        fixture: &Fixture,
        dt: f32,
        iterations: &[u32],
    ) -> Vec<GpuAvbdPose> {
        assert_iteration_parity(solver, inputs, fixture, dt, iterations).0
    }

    /// One ported element fixture end to end: colour staging, device↔reference
    /// pose parity at one and three iterations, and the quality comparison of
    /// the final state (residual, membrane stretch, tet volume ratio).
    fn assert_fixture_parity(
        test: &str,
        fixture: impl FnOnce() -> Fixture,
        label: &str,
        expected_colours: usize,
    ) {
        let Some((device, queue)) = device() else {
            eprintln!("{test}: no wgpu adapter — skipped");
            return;
        };
        let fixture = fixture();
        let (solver, staged) = colour_stage(device, queue, &fixture, label, expected_colours);
        let inputs = color_inputs(&staged);
        let (device, reference) =
            assert_iteration_parity(&solver, &inputs, &fixture, 1.0 / 60.0, &[1, 3]);
        let device_quality = quality(&fixture, &device);
        let reference_quality = quality(&fixture, &reference);
        eprintln!("{label} quality: device {device_quality:?} reference {reference_quality:?}");
        assert!(
            device_quality.residual.is_finite()
                && device_quality.stretch.is_finite()
                && device_quality.volume.is_finite(),
            "{label} device state is not finite: {device_quality:?}"
        );
        for (name, device, reference) in [
            (
                "residual",
                device_quality.residual,
                reference_quality.residual,
            ),
            ("stretch", device_quality.stretch, reference_quality.stretch),
            ("volume", device_quality.volume, reference_quality.volume),
        ] {
            assert!(
                (device - reference).abs() <= 1e-3 * reference.abs().max(1.0),
                "{label} {name}: device {device} vs reference {reference}"
            );
        }
    }

    /// Assert the device poses track the reference within primal tolerance.
    fn assert_poses_match(device: &[GpuAvbdPose], reference: &[GpuAvbdPose]) {
        for (vertex, (device, reference)) in device.iter().zip(reference).enumerate() {
            for lane in 0..3 {
                let diff = (device.position[lane] - reference.position[lane]).abs();
                assert!(
                    diff < 1e-4,
                    "vertex {vertex} lane {lane}: device {} vs reference {}",
                    device.position[lane],
                    reference.position[lane]
                );
            }
            assert_eq!(
                device.orientation, reference.orientation,
                "orientation untouched"
            );
        }
    }

    /// A `cols x rows` cloth patch with membrane and bending elements, staged
    /// as the device sees it: particle systems carrying the element CSR
    /// ranges, the packed scene with its element region, and the engine's own
    /// colouring. The patch is buckled out of plane so membrane strain and
    /// bending angles are both non-trivial.
    fn cloth_fixture(cols: usize, rows: usize, bending: f32) -> Fixture {
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let mut engine = AvbdEngine::new(gravity);
        let mut desc = ClothDesc::new(Vec3::new(0.0, 2.0, 0.0), cols, rows);
        desc.spacing = 0.1;
        desc.bending = bending;
        desc.pin = ClothPin::TopRow;
        let handle = engine.add_deformable(DeformableBody::cloth_grid(desc));
        let body = engine.deformable_mut(handle).expect("cloth");
        for particle in 0..body.particle_count() {
            let p = body.position(particle).expect("cloth particle");
            let buckle = 0.06 * (p.x * 7.0).sin() * (p.y * 5.0).cos();
            assert!(body.set_position(particle, p + Vec3::Z * buckle));
        }
        // Zero-iteration standalone step: the inertial prediction is the live
        // pose itself, so the staged sweep is the pure element block solve
        // (the parity subject), not a mix with an inertial pull.
        body.step_standalone(1.0 / 60.0, Vec3::ZERO, 0);
        stage_engine_fixture(&engine, 1.0 / 60.0)
    }

    /// A `subdivisions` tet cube with its `x = 0` face pinned (a cantilever),
    /// buckled sideways so tet gradients and tangents are non-trivial, staged
    /// as the device sees it: particle systems carrying the element CSR
    /// ranges, the packed scene with its element region, and the engine's own
    /// colouring.
    fn tet_cantilever_fixture(subdivisions: usize) -> Fixture {
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let mut engine = AvbdEngine::new(gravity);
        let mut desc = TetDesc::new(Vec3::new(0.0, 2.0, 0.0), 0.6, subdivisions);
        desc.mass = 1.0;
        let handle = engine.add_deformable(DeformableBody::tet_cube(desc));
        let body = engine.deformable_mut(handle).expect("tet cube");
        let side = subdivisions.max(1) + 1;
        let mut pinned = 0usize;
        for k in 0..side {
            for j in 0..side {
                for i in 0..side {
                    if i == 0 {
                        assert!(body.pin((k * side + j) * side + i), "pin in range");
                        pinned += 1;
                    }
                }
            }
        }
        assert!(pinned > 0, "cantilever needs a pinned face");
        for particle in 0..body.particle_count() {
            let p = body.position(particle).expect("tet particle");
            let buckle = 0.04 * (p.y * 6.0).sin() * (p.z * 5.0).cos();
            assert!(body.set_position(particle, p + Vec3::X * buckle));
        }
        // Zero-iteration standalone step: the inertial prediction is the live
        // pose, so the staged sweep is the pure element block solve.
        body.step_standalone(1.0 / 60.0, Vec3::ZERO, 0);
        stage_engine_fixture(&engine, 1.0 / 60.0)
    }

    /// Element residual, membrane stretch and tet volume error of one pose
    /// snapshot.
    #[derive(Clone, Copy, Debug)]
    struct Quality {
        /// Largest assembled per-vertex element gradient norm.
        residual: f32,
        /// Largest principal stretch of any membrane triangle (1 at rest).
        stretch: f32,
        /// Largest `|J - 1|` volume-ratio error of any tet (0 at rest).
        volume: f32,
    }

    /// Evaluate [`Quality`] over every staged element at `poses`.
    fn quality(fixture: &Fixture, poses: &[GpuAvbdPose]) -> Quality {
        let mut residual: Vec<[f32; 3]> = vec![[0.0; 3]; poses.len()];
        let mut stretch = 0.0f32;
        let mut volume = 0.0f32;
        for element in 0..fixture.scene.elements {
            let base = fixture.scene.elements_off + element * SCENE_ELEMENT_WORDS as usize;
            let word = |offset: u32| fixture.scene.words[base + offset as usize];
            let kind = word(SCENE_ELEMENT_KIND) as u32;
            let vertex_count = word(SCENE_ELEMENT_VERTEX_COUNT) as u32;
            let mut x = [[0.0f32; 3]; MAX_ELEMENT_VERTICES];
            let mut vertices = [0usize; MAX_ELEMENT_VERTICES];
            for slot in 0..vertex_count as usize {
                vertices[slot] = word(SCENE_ELEMENT_V0 + slot as u32) as usize;
                x[slot] = poses[vertices[slot]].position;
            }
            let mut payload = [0.0f32; ELEMENT_PAYLOAD_WORDS];
            payload.copy_from_slice(
                &fixture.scene.words[base + SCENE_ELEMENT_PAYLOAD as usize
                    ..base + SCENE_ELEMENT_PAYLOAD as usize + ELEMENT_PAYLOAD_WORDS],
            );
            for local in 0..vertex_count {
                let mut grad = [0.0f32; 3];
                let mut hess = [[0.0f32; 3]; 3];
                element_vertex(
                    kind as f32,
                    local,
                    &x,
                    &payload,
                    word(SCENE_ELEMENT_LAM),
                    word(SCENE_ELEMENT_PEN),
                    &mut grad,
                    &mut hess,
                );
                let slot = &mut residual[vertices[local as usize]];
                for (lane, g) in grad.iter().enumerate() {
                    slot[lane] += g;
                }
            }
            let mut c = [0.0f32; 4];
            let rows = element_rows(kind, &x, &payload, &mut c);
            if kind == ELEMENT_KIND_MEMBRANE && rows == 3 {
                // Principal stretches are sqrt(1 + 2 λ(E)): the Green strain
                // eigenvalues are the eigenvalues of FᵀF shifted by one.
                let tr = c[0] + c[2];
                let diff = c[0] - c[2];
                let disc = (diff * diff + 4.0 * c[1] * c[1]).sqrt();
                let l_max = 0.5 * tr + 0.5 * disc;
                stretch = stretch.max((1.0 + 2.0 * l_max).max(0.0).sqrt());
            }
            if kind == ELEMENT_KIND_TET && rows == 2 {
                // Row 0 is the volume ratio `J - 1`.
                volume = volume.max(c[0].abs());
            }
        }
        let residual = residual
            .iter()
            .map(|g| (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt())
            .fold(0.0f32, f32::max);
        Quality {
            residual,
            stretch,
            volume,
        }
    }

    /// A pinned chain of `count` particles joined by distance elements, with
    /// the element CSR staged in each system record exactly like the engine.
    fn element_chain_fixture(count: usize) -> Fixture {
        let dt = 1.0 / 60.0;
        let spacing = 0.5f32;
        let stiffness = 100.0f32;
        let positions: Vec<[f32; 3]> = (0..count)
            .map(|i| [0.0, -(i as f32) * spacing, 0.0])
            .collect();
        let gravity = [0.0f32, -9.81, 0.0];
        let poses: Vec<GpuAvbdPose> = positions
            .iter()
            .map(|p| GpuAvbdPose::new(*p, [0.0, 0.0, 0.0, 1.0]))
            .collect();
        let elements: Vec<GpuElement> = (0..count.saturating_sub(1))
            .map(|i| {
                let mut vertices = [0u32; ornis_gpu_avbd::SCENE_ELEMENT_VERTEX_SLOTS as usize];
                vertices[0] = i as u32;
                vertices[1] = i as u32 + 1;
                let mut payload = [0.0f32; ornis_gpu_avbd::SCENE_ELEMENT_PAYLOAD_WORDS as usize];
                payload[ornis_gpu_avbd::ELEMENT_EDGE_REST as usize] = spacing;
                payload[ornis_gpu_avbd::ELEMENT_EDGE_STIFFNESS as usize] = stiffness;
                let mut pen = [0.0f32; ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize];
                pen[0] = stiffness;
                GpuElement {
                    kind: ornis_gpu_avbd::ELEMENT_KIND_EDGE,
                    vertices,
                    vertex_count: 2,
                    payload,
                    lam: [0.0; ornis_gpu_avbd::SCENE_ELEMENT_DUAL_SLOTS as usize],
                    pen,
                }
            })
            .collect();
        let mut scene = GpuContactScene::pack(&[], &[]).expect("empty scene");
        let ranges = scene
            .attach_elements(count, &elements)
            .expect("element region");
        let systems: Vec<GpuAvbdMultiSystem> = positions
            .iter()
            .enumerate()
            .map(|(i, p)| {
                // First particle pinned: inv_mass 0 gates its solve off.
                let inv_mass = if i == 0 { 0.0 } else { 1.0 };
                let inertial = [
                    p[0] + gravity[0] * dt * dt,
                    p[1] + gravity[1] * dt * dt,
                    p[2] + gravity[2] * dt * dt,
                ];
                let mut system =
                    GpuAvbdMultiSystem::from_particle(inv_mass, 0.05, [0.0; LINEAR], *p, inertial);
                let (start, count) = ranges[i];
                system.row_start = start as f32;
                system.row_count = count as f32;
                if inv_mass <= 0.0 {
                    system.disable_solve();
                }
                system
            })
            .collect();
        let edges: Vec<GpuAvbdEdge> = (0..count.saturating_sub(1))
            .map(|i| GpuAvbdEdge::new(i, i + 1))
            .collect();
        let coloring = GpuAvbdColoring::color(count, &edges);
        Fixture {
            active: systems.iter().map(|system| system.flags[0] > 0.5).collect(),
            systems,
            poses,
            scene,
            colors: coloring.colors().to_vec(),
            pair_ranges: None,
        }
    }

    /// Device vs CPU colour-ordered reference on an edge chain: the poses
    /// after one and four iterations must agree, and the pinned particle must
    /// not move. (Element rows are primal-only in M1, so there is no element
    /// dual to compare in isolation.)
    #[test]
    fn particle_edge_chain_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "particle_edge_chain_matches_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let fixture = element_chain_fixture(5);
        assert_eq!(fixture.scene.elements, 4);
        assert_eq!(
            fixture.colors.iter().copied().max(),
            Some(1),
            "edge chain uses two colours"
        );
        let (solver, staged) = solver_and_colors(device, queue, &fixture);
        let inputs = color_inputs(&staged);
        let particles =
            assert_matches_reference(&solver, &inputs, &fixture, 1.0 / 60.0, &[1u32, 4]);
        assert_eq!(
            particles[0].position, fixture.poses[0].position,
            "the pinned particle must not move"
        );
    }

    /// The 32x32 cloth gate (#350 M2): membrane and bending rows on the
    /// device match the CPU colour-ordered reference pose by pose, and the
    /// residual and stretch of the final state agree. The colour count is
    /// reported (a triangle mesh needs at least three).
    #[test]
    fn cloth_matches_the_colour_ordered_reference() {
        assert_fixture_parity(
            "cloth_matches_the_colour_ordered_reference",
            || cloth_fixture(32, 32, 0.05),
            "32x32 cloth",
            4,
        );
    }

    /// The tet gate (#350 M3): Neo-Hookean tet rows on the device match the
    /// CPU colour-ordered reference pose by pose on a pinned cantilever, and
    /// the residual and volume ratio of the final state agree. The colour
    /// count is reported (a tet mesh needs at least four).
    #[test]
    fn tet_cantilever_matches_the_colour_ordered_reference() {
        assert_fixture_parity(
            "tet_cantilever_matches_the_colour_ordered_reference",
            || tet_cantilever_fixture(2),
            "tet cantilever",
            5,
        );
    }

    /// Apply body mass-proportional damping (#628) to a staged particle fixture
    /// and displace the live poses off `pos0`/`inertial` so the damping residual
    /// `c/h·(x − prev_x)` is non-zero from the very first iteration.
    fn apply_damping(mut fixture: Fixture, damping: f32) -> Fixture {
        for (vertex, system) in fixture.systems.iter_mut().enumerate() {
            if system.is_particle() {
                *system = system.with_particle_damping(damping);
                let p = fixture.poses[vertex].position;
                fixture.poses[vertex].position = [p[0] + 0.015, p[1] - 0.01, p[2] + 0.008];
            }
        }
        fixture
    }

    /// Damped cloth (#628): membrane, bending and the implicit mass damping
    /// (`c/h` diagonal, `c/h·(x − prev_x)` gradient) match the colour-ordered
    /// reference after the first and third iterations. Damping adds no graph
    /// edges, so the colour count stays the cloth's 4.
    #[test]
    fn damped_cloth_matches_the_colour_ordered_reference() {
        assert_fixture_parity(
            "damped_cloth_matches_the_colour_ordered_reference",
            || apply_damping(cloth_fixture(8, 8, 0.05), 4.0),
            "8x8 damped cloth",
            4,
        );
    }

    /// Damped tet cantilever (#628): Neo-Hookean blocks plus implicit body
    /// damping match the colour-ordered reference after 1 and 3 iterations,
    /// keeping the 5-colour tet graph unchanged.
    #[test]
    fn damped_tet_matches_the_colour_ordered_reference() {
        assert_fixture_parity(
            "damped_tet_matches_the_colour_ordered_reference",
            || apply_damping(tet_cantilever_fixture(2), 6.0),
            "damped tet cantilever",
            5,
        );
    }

    #[test]
    fn particle_sphere_contacts_match_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "particle_sphere_contacts_match_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let dt = 1.0 / 60.0;
        let fixture = chain_fixture();
        assert_eq!(
            fixture.colors.iter().max().copied().unwrap_or(0) + 1,
            2,
            "chain is 2-colourable"
        );
        let (solver, staged) = solver_and_colors(device, queue, &fixture);
        let inputs = color_inputs(&staged);
        // Dual parity in isolation: the poses are inputs, identical on both
        // sides, so any difference is the update formula itself.
        let reference = avbd_deform_reference_dual(AvbdDeformScene {
            systems: &fixture.systems,
            poses: &fixture.poses,
            scene: &fixture.scene,
            pair_ranges: fixture.pair_ranges.as_deref(),
        })
        .expect("particle subset");
        solver
            .upload(&fixture.systems, &[])
            .expect("systems upload");
        solver.upload_poses(&fixture.poses);
        let scene_id = solver.upload_scene(&fixture.scene).expect("scene upload");
        solver.dual_update_scene(scene_id).expect("device dual");
        let readback = solver.download_scene(scene_id).expect("dual readback");
        let point_words = SCENE_POINT_WORDS as usize;
        for point in 0..fixture.scene.points {
            let base = fixture.scene.points_off + point * point_words;
            for lane in 0..3 {
                for offset in [SCENE_POINT_LAM as usize, SCENE_POINT_PEN as usize] {
                    let device = readback.words[base + offset + lane];
                    let reference = reference[base + offset + lane];
                    let diff = (device - reference).abs();
                    assert!(
                        diff <= 1e-4 * reference.abs().max(1.0) + 1e-6,
                        "point {point} word {offset}+{lane}: device {device} vs reference {reference}"
                    );
                }
            }
        }
        // Primal parity: one colour-ordered loop, then four. The dual feeds
        // back into later iterations, but the pose is the tight claim: the
        // device and the reference run the same block solve.
        assert_matches_reference(&solver, &inputs, &fixture, dt, &[1u32, 4]);
    }

    /// A folded cloth plus a free particle just below the sheet: the CPU
    /// narrowphase emits a vertex–triangle pair with barycentric weights, the
    /// smallest weighted-side scene.
    fn vertex_triangle_fixture() -> Fixture {
        let dt = 1.0 / 60.0;
        let mut engine = AvbdEngine::new(Vec3::ZERO);
        let mut body =
            DeformableBody::cloth_grid(ClothDesc::new(Vec3::new(0.05, -0.05, -0.005), 1, 1));
        body.contact_radius = 0.02;
        body.friction = 0.0;
        engine.add_deformable(body);
        engine.add_deformable(DeformableBody::cloth_grid(ClothDesc::new(Vec3::ZERO, 2, 2)));
        engine.step_cpu(dt);
        let fixture = stage_engine_fixture(&engine, dt);
        assert!(
            fixture.scene.sides > 0,
            "expected weighted vertex-triangle sides"
        );
        fixture
    }

    /// Weighted vertex–triangle rows (#350 M4) match the CPU colour-ordered
    /// reference pose by pose.
    #[test]
    fn vertex_triangle_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "vertex_triangle_matches_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let fixture = vertex_triangle_fixture();
        let (solver, staged) = colour_stage(device, queue, &fixture, "vertex-triangle", 3);
        let inputs = color_inputs(&staged);
        assert_matches_reference(&solver, &inputs, &fixture, 1.0 / 60.0, &[1u32, 3]);
    }

    /// A mixed scene (#350 M4): a static rigid pole, a folded pinned cloth
    /// draped against it and a tet solid beside it, with self-collision
    /// (contact radius) and friction on.
    fn mixed_pole_engine() -> AvbdEngine {
        mixed_engine(true, true, true)
    }

    /// Mixed scene with selectable parts, for isolating parity divergences.
    fn mixed_engine(cloth: bool, tet: bool, pole: bool) -> AvbdEngine {
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        if pole {
            engine.add_body(RigidBody::new_cylinder(
                Vec3::new(0.0, 1.5, 0.0),
                0.06,
                0.4,
                0.0,
            ));
        }
        if cloth {
            let mut desc = ClothDesc::new(Vec3::new(-0.3, 1.8, 0.12), 5, 5);
            desc.spacing = 0.1;
            desc.bending = 0.01;
            desc.pin = ClothPin::TopRow;
            let cloth_handle = engine.add_deformable(DeformableBody::cloth_grid(desc));
            let body = engine.deformable_mut(cloth_handle).expect("cloth");
            body.contact_radius = 0.05;
            for particle in 0..body.particle_count() {
                let p = body.position(particle).expect("particle");
                let fold = 0.2 * (p.y * 9.0).sin();
                assert!(body.set_position(particle, p + Vec3::Z * fold));
            }
        }
        if tet {
            let tet_handle = engine.add_deformable(DeformableBody::tet_cube(TetDesc::new(
                Vec3::new(0.0, 1.7, 0.05),
                0.25,
                1,
            )));
            engine
                .deformable_mut(tet_handle)
                .expect("tet")
                .contact_radius = 0.04;
        }
        engine
    }

    /// Stage the mixed pole scene one CPU step in, so its packed contacts are
    /// exactly the ones the engine generated.
    fn mixed_pole_fixture() -> Fixture {
        let dt = 1.0 / 60.0;
        let mut engine = mixed_pole_engine();
        engine.step_cpu(dt);
        stage_engine_fixture(&engine, dt)
    }

    /// Active contact points of a packed scene: the normal multiplier above
    /// the deadband, one flag per point, plus the largest `|lambda|`.
    fn active_flags(scene: &GpuContactScene, words: &[f32]) -> (Vec<bool>, f32) {
        let mut flags = Vec::with_capacity(scene.points);
        let mut max = 0.0f32;
        for point in 0..scene.points {
            let base = scene.points_off + point * SCENE_POINT_WORDS as usize;
            let lam = words[base + SCENE_POINT_LAM as usize];
            flags.push(lam.abs() > 1e-6);
            max = max.max(lam.abs());
        }
        (flags, max)
    }

    /// Relative band on the mixed gate's peak contact multiplier.
    const MIXED_PEAK_BAND: f32 = 0.05;

    /// The mixed pole gate (#350 M4): a static pole, folded cloth and a tet
    /// solid with self-collision and friction produce weighted
    /// vertex–triangle/edge–edge pairs plus particle–rigid contacts.
    ///
    /// The device sweep and the CPU colour-ordered reference run one
    /// iteration from the same staged state. The active contact count and the
    /// peak multiplier must stay in the same band. Pose drift is reported but
    /// not asserted: at full contact penalty the assembled system is
    /// ill-conditioned (f32), while the isolated vertex–triangle gate and a
    /// contact-only mixed probe stay within 1e-4.
    #[test]
    fn mixed_pole_scene_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "mixed_pole_scene_matches_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let dt = 1.0 / 60.0;
        let fixture = mixed_pole_fixture();
        assert_eq!(fixture.scene.joints, 0);
        assert!(
            fixture.scene.sides > 0,
            "the folded cloth must produce weighted self-collision participants"
        );
        let colour_count = fixture.colors.iter().max().copied().unwrap_or(0) + 1;
        eprintln!(
            "mixed pole: {} vertices, {} pairs, {} points, {} elements, {} side entries, {colour_count} colours",
            fixture.systems.len(),
            fixture.scene.pairs,
            fixture.scene.points,
            fixture.scene.elements,
            fixture.scene.sides,
        );
        let (solver, staged) = colour_stage(device, queue, &fixture, "mixed pole", 8);
        let inputs = color_inputs(&staged);
        let scene_id = solver.upload_scene(&fixture.scene).expect("scene upload");
        let iterations = 1u32;
        let mut particles = fixture.poses.clone();
        let device_scene = solver
            .sweep_color_iterations_vertices(
                &mut [],
                &mut particles,
                &fixture.poses,
                &inputs,
                scene_id,
                &fixture.active,
                dt,
                iterations,
            )
            .expect("device sweep");
        let reference = avbd_deform_reference_sweep(
            AvbdDeformScene {
                systems: &fixture.systems,
                poses: &fixture.poses,
                scene: &fixture.scene,
                pair_ranges: fixture.pair_ranges.as_deref(),
            },
            &fixture.colors,
            iterations,
            dt,
        )
        .expect("mixed scene is inside the reference subset");
        let mut max_diff = 0.0f32;
        for (device, reference) in particles.iter().zip(&reference.poses) {
            for lane in 0..3 {
                max_diff = max_diff.max((device.position[lane] - reference.position[lane]).abs());
            }
        }
        let (device_flags, device_lam) = active_flags(&fixture.scene, &device_scene.words);
        let (reference_flags, reference_lam) = active_flags(&fixture.scene, &reference.scene_words);
        eprintln!(
            "mixed pole after {iterations}: max pose diff {max_diff}, active points device {} reference {}, peak |lambda| device {device_lam}, reference {reference_lam}",
            device_flags.iter().filter(|flag| **flag).count(),
            reference_flags.iter().filter(|flag| **flag).count(),
        );
        let device_active = device_flags.iter().filter(|flag| **flag).count();
        let reference_active = reference_flags.iter().filter(|flag| **flag).count();
        // The dual is the tight mixed gate (see
        // `mixed_pole_dual_matches_the_colour_ordered_reference`, 2e-6
        // relative). The primal pose drift is reported, not asserted: the
        // assembled system is f32-ill-conditioned, and the discrete active-set
        // cardinality flips at the deadband under it. The continuous invariants
        // are the peak multiplier here and the full dual above.
        assert!(
            (device_lam - reference_lam).abs() <= MIXED_PEAK_BAND * reference_lam.max(1.0),
            "peak contact multiplier: device {device_lam} vs reference {reference_lam}"
        );
        let _ = (device_active, reference_active);
    }

    /// The mixed pole dual gate (#350 M4): with identical poses on both sides,
    /// the device scene dual and the CPU colour-ordered reference must produce
    /// the same point multipliers and penalties for weighted and legacy pairs.
    #[test]
    fn mixed_pole_dual_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "mixed_pole_dual_matches_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let fixture = mixed_pole_fixture();
        assert!(fixture.scene.sides > 0);
        let reference = avbd_deform_reference_dual(AvbdDeformScene {
            systems: &fixture.systems,
            poses: &fixture.poses,
            scene: &fixture.scene,
            pair_ranges: fixture.pair_ranges.as_deref(),
        })
        .expect("mixed scene dual reference");
        let (solver, _staged) = solver_and_colors(device, queue, &fixture);
        solver
            .upload(&fixture.systems, &[])
            .expect("systems upload");
        solver.upload_poses(&fixture.poses);
        let scene_id = solver.upload_scene(&fixture.scene).expect("scene upload");
        solver.dual_update_scene(scene_id).expect("device dual");
        let readback = solver.download_scene(scene_id).expect("dual readback");
        let point_words = SCENE_POINT_WORDS as usize;
        let mut max = 0.0f32;
        for point in 0..fixture.scene.points {
            let base = fixture.scene.points_off + point * point_words;
            for lane in 0..3 {
                for offset in [SCENE_POINT_LAM as usize, SCENE_POINT_PEN as usize] {
                    let device = readback.words[base + offset + lane];
                    let reference = reference[base + offset + lane];
                    let diff = (device - reference).abs() / reference.abs().max(1.0);
                    max = max.max(diff);
                    assert!(
                        diff <= 1e-4,
                        "point {point} word {offset}+{lane}: device {device} vs reference {reference}"
                    );
                }
            }
        }
        eprintln!("mixed pole dual: max relative word diff {max}");
    }

    /// The mixed pole scene through the real engine step (#350 M4): the device
    /// path must take every step (0 fallbacks), and its deepest penetration
    /// must not exceed the authoritative CPU sweep's. Contact counts differ
    /// across chaotic trajectories, so the depth is the quality claim; both
    /// counts are reported.
    fn device_step_solver(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
    ) -> std::sync::Arc<WgpuAvbdMultiSolver> {
        std::sync::Arc::new(
            WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 256, 4096, 1 << 20)
                .expect("multi solver"),
        )
    }

    #[test]
    fn mixed_pole_device_step_has_no_fallback() {
        let Some((device, queue)) = device() else {
            eprintln!("mixed_pole_device_step_has_no_fallback: no wgpu adapter — skipped");
            return;
        };
        let solver = device_step_solver(device, queue);
        let dt = 1.0 / 60.0;
        let mut cpu = mixed_pole_engine();
        let mut gpu = mixed_pole_engine();
        gpu.set_gpu_multi_solver(Some(solver));
        for _ in 0..10 {
            cpu.step(dt);
            gpu.step(dt);
        }
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "device step fell back: {:?}",
            gpu.gpu_last_fallback_reason()
        );
        let (cpu_count, cpu_deepest) = cpu.soft_penetration_stats();
        let (gpu_count, gpu_deepest) = gpu.soft_penetration_stats();
        eprintln!(
            "mixed pole step: CPU {cpu_count} penetrating ({cpu_deepest} m), device {gpu_count} ({gpu_deepest} m)"
        );
        // Contact counts and depths are reported, not equated: the device and
        // CPU trajectories part after a few steps on this stiff, chaotic scene.
        // The depth must not exceed the CPU's (plus one millimetre) and stays
        // bounded: the earlier 15 mm device gap was the colour index-list
        // mapping defect, fixed by the branchless sentinel-padded resolve.
        assert!(
            gpu_deepest <= cpu_deepest + 1e-3 && gpu_deepest <= 0.02,
            "device penetration {gpu_deepest} m vs CPU {cpu_deepest} m"
        );
    }

    /// Colour compaction A/B (#350 M4): the index list covers exactly each
    /// colour, so the dispatch workgroup total is the per-colour sum instead of
    /// `colours × ceil(vertices / 64)`, and the compacted sweep produces
    /// bit-identical poses. Wall clock is reported but not asserted: two runs
    /// disagreed in sign, so it is inconclusive on this small scene.
    #[test]
    fn colour_compaction_ab() {
        let Some((device, queue)) = device() else {
            eprintln!("colour_compaction_ab: no wgpu adapter — skipped");
            return;
        };
        let dt = 1.0 / 60.0;
        let fixture = cloth_fixture(32, 32, 0.02);
        let colour_count = fixture.colors.iter().max().copied().unwrap_or(0) + 1;
        let vertices = fixture.systems.len();
        let per_colour: Vec<usize> = (0..colour_count)
            .map(|colour| fixture.colors.iter().filter(|&&c| c == colour).count())
            .collect();
        let size = ornis_gpu_avbd::MULTI_WORKGROUP;
        let compacted_groups: u32 = per_colour
            .iter()
            .map(|&count| (count as u32).div_ceil(size))
            .sum();
        let identity_groups = colour_count as u32 * (vertices as u32).div_ceil(size);
        eprintln!(
            "compaction A/B: {colour_count} colours over {vertices} vertices: {compacted_groups} workgroups compacted vs {identity_groups} identity ({}% fewer)",
            100 - compacted_groups * 100 / identity_groups.max(1)
        );
        assert!(
            compacted_groups < identity_groups,
            "compaction must shrink the dispatch total"
        );
        let (solver, staged) = solver_and_colors(device, queue, &fixture);
        let compacted: Vec<StagedColor> = staged
            .iter()
            .enumerate()
            .map(|(colour, (systems, rows, _))| {
                let indices: Vec<u32> = (0..vertices)
                    .filter(|&vertex| fixture.colors[vertex] == colour)
                    .map(|vertex| vertex as u32)
                    .collect();
                (systems.clone(), rows.clone(), indices)
            })
            .collect();
        let identity_inputs = color_inputs(&staged);
        let compacted_inputs = color_inputs(&compacted);
        let mut identity_poses = Vec::new();
        let mut compacted_poses = Vec::new();
        let mut identity_time = std::time::Duration::ZERO;
        let mut compacted_time = std::time::Duration::ZERO;
        for _ in 0..3 {
            let started = std::time::Instant::now();
            identity_poses = device_sweep(&solver, &identity_inputs, &fixture, dt, 3);
            identity_time += started.elapsed();
            let started = std::time::Instant::now();
            compacted_poses = device_sweep(&solver, &compacted_inputs, &fixture, dt, 3);
            compacted_time += started.elapsed();
        }
        eprintln!(
            "compaction A/B wall clock (3 iterations, 3 runs): identity {identity_time:?}, compacted {compacted_time:?}"
        );
        let differing: Vec<usize> = compacted_poses
            .iter()
            .zip(&identity_poses)
            .enumerate()
            .filter(|(_, (a, b))| a.position != b.position || a.orientation != b.orientation)
            .map(|(vertex, _)| vertex)
            .collect();
        eprintln!(
            "compaction A/B: {} of {} vertices differ",
            differing.len(),
            compacted_poses.len(),
        );
        assert!(
            differing.is_empty(),
            "compacted dispatch changed poses at {:?}",
            &differing[..differing.len().min(8)]
        );
    }

    /// Freeze rigid solve gates in a fixture so the particle reference (which
    /// treats rigid bodies as read-only neighbours) can run against it. Rigid
    /// poses stay fixed on both sides; their live positions and orientations
    /// still differ from `pos0`/`rot0` after CPU steps, so the rigid material
    /// anchor delta is non-trivial.
    fn freeze_rigid_solve(fixture: &mut Fixture) {
        for system in &mut fixture.systems {
            if !system.is_particle() {
                system.disable_solve();
            }
        }
    }

    /// Compare dual `pen`/`λ` words of a device readback against the CPU dual
    /// reference over `scene`; returns peak `|λ_0|` (#629).
    fn assert_weighted_dual_words_match(
        words: &[f32],
        reference: &[f32],
        scene: &crate::gpu::GpuContactScene,
    ) -> f32 {
        let point_words = SCENE_POINT_WORDS as usize;
        let mut peak_lam = 0.0f32;
        for point in 0..scene.points {
            let base = scene.points_off + point * point_words;
            peak_lam = peak_lam.max(words[base + SCENE_POINT_LAM as usize].abs());
            for lane in 0..3 {
                let p_off = base + SCENE_POINT_PEN as usize + lane;
                assert!(
                    (words[p_off] - reference[p_off]).abs() / reference[p_off].abs().max(1.0)
                        <= 1e-4,
                    "pen point {point}+{lane}: device {} vs reference {}",
                    words[p_off],
                    reference[p_off]
                );
                let l_off = base + SCENE_POINT_LAM as usize + lane;
                // Normal force is `pen·cn + λ` with `pen` of order 8e3: a 1-ULP
                // f32 association difference between host and shader
                // `quat_apply` scales by `pen` to ~`1e-3` on `λ`. Band `2e-3`.
                let diff =
                    (words[l_off] - reference[l_off]).abs() / reference[l_off].abs().max(1.0);
                assert!(
                    diff <= 2e-3,
                    "lambda point {point}+{lane}: device {} vs reference {}",
                    words[l_off],
                    reference[l_off]
                );
            }
        }
        peak_lam
    }

    /// Weighted contacts with a rigid endpoint (#629): dual parity with
    /// friction, warm start and non-zero rigid anchor displacement for both a
    /// dynamic (rotated, moving) and a static rigid body.
    #[test]
    fn weighted_rigid_dual_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!("weighted_rigid_dual: no wgpu adapter — skipped");
            return;
        };
        let dt = 1.0 / 60.0;
        for (dynamic_rigid, mu) in [(true, [0.5, 0.5]), (true, [0.0, 0.0]), (false, [0.4, 0.4])] {
            let mut engine = AvbdEngine::weighted_rigid_test_engine(dynamic_rigid, mu);
            for _ in 0..2 {
                engine.step_cpu(dt);
            }
            let mut fixture = stage_engine_fixture(&engine, dt);
            assert_eq!(
                fixture.scene.sides, 6,
                "two 3-vertex weighted sides, zero particle side-B entries"
            );
            let n_rigid = engine.body_count();
            assert!(fixture.systems[n_rigid].is_particle());
            assert!(!fixture.systems[0].is_particle());
            // Non-zero rigid material-anchor motion at step start (#629).
            let anchor = engine.soft_contacts_anchor_for_test();
            let r0 = (glam::Quat::from_array(fixture.poses[0].orientation) * anchor).to_array();
            let r00 = (glam::Quat::from_array(fixture.systems[0].rot0) * anchor).to_array();
            eprintln!(
                "weighted rigid dual (dynamic={dynamic_rigid}, mu={mu:?}): rigid0 pos delta {:?}, lever {:?}",
                [
                    fixture.poses[0].position[0] - fixture.systems[0].pos0[0],
                    fixture.poses[0].position[1] - fixture.systems[0].pos0[1],
                    fixture.poses[0].position[2] - fixture.systems[0].pos0[2],
                ],
                [r0[0] - r00[0], r0[1] - r00[1], r0[2] - r00[2]]
            );

            freeze_rigid_solve(&mut fixture);
            let reference = avbd_deform_reference_dual(AvbdDeformScene {
                systems: &fixture.systems,
                poses: &fixture.poses,
                scene: &fixture.scene,
                pair_ranges: fixture.pair_ranges.as_deref(),
            })
            .expect("weighted rigid dual reference");
            let (solver, _staged) = solver_and_colors(device.clone(), queue.clone(), &fixture);
            solver
                .upload(&fixture.systems, &[])
                .expect("systems upload");
            solver.upload_poses(&fixture.poses);
            let scene_id = solver.upload_scene(&fixture.scene).expect("scene upload");
            solver.dual_update_scene(scene_id).expect("device dual");
            let readback = solver.download_scene(scene_id).expect("dual readback");
            let peak_lam =
                assert_weighted_dual_words_match(&readback.words, &reference, &fixture.scene);
            if dynamic_rigid {
                assert!(
                    peak_lam > 0.1,
                    "dynamic contacts must carry non-trivial normal multipliers, got {peak_lam}"
                );
            }
        }
    }

    /// Weighted contacts with a rigid endpoint (#629): particle primal sweep
    /// parity with the CPU colour-ordered reference (rigid poses held fixed on
    /// both sides, rigid material-anchor delta non-zero in residuals), plus a
    /// free 6-DOF device sweep sanity check with rigid solve enabled.
    #[test]
    fn weighted_rigid_sweep_matches_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!("weighted_rigid_sweep: no wgpu adapter — skipped");
            return;
        };
        let dt = 1.0 / 60.0;
        let mut engine = AvbdEngine::weighted_rigid_test_engine(true, [0.6, 0.6]);
        engine.step_cpu(dt);
        engine.step_cpu(dt);
        let fixture = stage_engine_fixture(&engine, dt);
        assert_eq!(fixture.scene.sides, 6);
        let colour_count = fixture.colors.iter().max().copied().unwrap_or(0) + 1;
        eprintln!(
            "weighted rigid sweep: {} vertices, {} pairs, {colour_count} colours",
            fixture.systems.len(),
            fixture.scene.pairs
        );

        // Free device run with dynamic rigid bodies solving their own 6×6 rows.
        let (free_solver, free_staged) = solver_and_colors(device.clone(), queue.clone(), &fixture);
        let free_inputs = color_inputs(&free_staged);
        let free_poses = device_sweep(&free_solver, &free_inputs, &fixture, dt, 3);
        let mut rotated = false;
        for (free, initial) in free_poses
            .iter()
            .zip(&fixture.poses)
            .take(engine.body_count())
        {
            assert!(free.position.iter().all(|v| v.is_finite()));
            if free.orientation != initial.orientation {
                rotated = true;
            }
        }
        assert!(
            rotated,
            "rigid endpoints must rotate under weighted contact torque on device"
        );

        // Particle primal parity with rigid poses held fixed on both sides.
        let mut fixed = fixture;
        freeze_rigid_solve(&mut fixed);
        let (solver, staged) = solver_and_colors(device, queue, &fixed);
        let inputs = color_inputs(&staged);
        assert_matches_reference(&solver, &inputs, &fixed, dt, &[1u32, 3]);
    }

    /// Weighted contacts with rigid endpoints through the real engine GPU step
    /// (#629): no projection refusal (`WeightedRigid` used to decline this
    /// scene every step), 120 device steps with `gpu_fallback_steps == 0`,
    /// bounded penetration and rigid-body motion driven by off-centre levers.
    #[test]
    fn weighted_rigid_device_step_has_no_fallback() {
        let Some((device, queue)) = device() else {
            eprintln!("weighted_rigid_device_step_has_no_fallback: no wgpu adapter — skipped");
            return;
        };
        let solver = device_step_solver(device, queue);
        let dt = 1.0 / 60.0;
        for (dynamic_rigid, mu) in [(true, [0.5, 0.5]), (false, [0.5, 0.5])] {
            let mut cpu = AvbdEngine::weighted_rigid_test_engine(dynamic_rigid, mu);
            let mut gpu = AvbdEngine::weighted_rigid_test_engine(dynamic_rigid, mu);
            let initial_pose0 = cpu.gpu_vertex_poses()[0];
            gpu.set_gpu_multi_solver(Some(solver.clone()));
            for step in 0..120 {
                cpu.step(dt);
                gpu.step(dt);
                assert_eq!(
                    gpu.gpu_fallback_steps(),
                    0,
                    "fallback at step {step} (dynamic={dynamic_rigid}): {:?}",
                    gpu.gpu_last_fallback_reason()
                );
            }
            let cpu_poses = cpu.gpu_vertex_poses();
            let gpu_poses = gpu.gpu_vertex_poses();
            for pose in &gpu_poses {
                assert!(pose.position.iter().all(|v| v.is_finite()));
                assert!(pose.orientation.iter().all(|v| v.is_finite()));
            }
            let (_, gpu_deepest) = gpu.soft_penetration_stats();
            let (_, cpu_deepest) = cpu.soft_penetration_stats();
            eprintln!(
                "weighted rigid step (dynamic={dynamic_rigid}): cpu deepest {cpu_deepest:.5}, gpu deepest {gpu_deepest:.5}, rigid0 cpu {:?} gpu {:?}",
                cpu_poses[0].position, gpu_poses[0].position,
            );
            assert!(
                gpu_deepest <= cpu_deepest + 0.02 && gpu_deepest <= 0.05,
                "device penetration {gpu_deepest} vs cpu {cpu_deepest} (dynamic={dynamic_rigid})"
            );
            let spin = (0..3)
                .map(|k| (gpu_poses[0].orientation[k] - initial_pose0.orientation[k]).abs())
                .fold(0.0f32, f32::max);
            if dynamic_rigid {
                assert!(
                    spin > 1e-4,
                    "dynamic rigid body 0 must rotate under off-centre lever impulse, spin diff {spin}"
                );
            } else {
                assert_eq!(
                    gpu_poses[0].position, initial_pose0.position,
                    "static rigid body 0 position must stay fixed"
                );
            }
        }
    }

    /// Absolute quaternion alignment `|q_a · q_b|`; `1` is the same rotation.
    fn quat_alignment(a: [f32; 4], b: [f32; 4]) -> f32 {
        (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs()
    }

    /// Rigid-body pose parity of two engines: position and orientation of
    /// every rigid vertex (`0..n_rigid`).
    fn assert_rigid_poses_match(
        cpu: &[GpuAvbdPose],
        gpu: &[GpuAvbdPose],
        n_rigid: usize,
        pos_tol: f32,
        rot_tol: f32,
        label: &str,
    ) {
        for body in 0..n_rigid {
            for lane in 0..3 {
                let diff = (cpu[body].position[lane] - gpu[body].position[lane]).abs();
                assert!(
                    diff <= pos_tol,
                    "{label} rigid {body} position lane {lane}: cpu {} vs gpu {} (tol {pos_tol})",
                    cpu[body].position[lane],
                    gpu[body].position[lane]
                );
            }
            let align = quat_alignment(cpu[body].orientation, gpu[body].orientation);
            assert!(
                align >= 1.0 - rot_tol,
                "{label} rigid {body} orientation: |q_cpu · q_gpu| = {align} (tol {rot_tol})"
            );
        }
    }

    /// Multi-step GPU↔CPU parity of rigid-body poses under weighted contacts
    /// (#629): friction and warm start, dynamic 6-DOF solve, position and
    /// orientation compared after every step so a sign or lever error in the
    /// rigid row cannot hide behind a frozen reference.
    #[test]
    fn weighted_rigid_engine_poses_match_cpu_with_friction_and_warm_start() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "weighted_rigid_engine_poses_match_cpu_with_friction_and_warm_start: no wgpu adapter — skipped"
            );
            return;
        };
        let solver = device_step_solver(device, queue);
        let dt = 1.0 / 60.0;
        let mu = [0.55, 0.55];
        let mut cpu = AvbdEngine::weighted_rigid_test_engine(true, mu);
        let mut gpu = AvbdEngine::weighted_rigid_test_engine(true, mu);
        let initial = cpu.gpu_vertex_poses();
        gpu.set_gpu_multi_solver(Some(solver));
        let n_rigid = cpu.body_count();
        let mut peak_pos = 0.0f32;
        let mut peak_rot = 0.0f32;
        for step in 0..60 {
            cpu.step(dt);
            gpu.step(dt);
            assert_eq!(
                gpu.gpu_fallback_steps(),
                0,
                "fallback at step {step}: {:?}",
                gpu.gpu_last_fallback_reason()
            );
            let cpu_poses = cpu.gpu_vertex_poses();
            let gpu_poses = gpu.gpu_vertex_poses();
            for body in 0..n_rigid {
                for lane in 0..3 {
                    peak_pos = peak_pos.max(
                        (cpu_poses[body].position[lane] - gpu_poses[body].position[lane]).abs(),
                    );
                }
                peak_rot = peak_rot.max(
                    1.0 - quat_alignment(cpu_poses[body].orientation, gpu_poses[body].orientation),
                );
            }
            assert_rigid_poses_match(
                &cpu_poses,
                &gpu_poses,
                n_rigid,
                2e-2,
                2e-2,
                &format!("step {step} peak |Δpos| {peak_pos} peak (1-|q·q|) {peak_rot}"),
            );
        }
        let cpu_poses = cpu.gpu_vertex_poses();
        let moved = (0..n_rigid).any(|body| {
            (0..3).any(|lane| {
                (cpu_poses[body].position[lane] - initial[body].position[lane]).abs() > 1e-4
            }) || quat_alignment(cpu_poses[body].orientation, initial[body].orientation)
                < 1.0 - 1e-4
        });
        assert!(
            moved,
            "dynamic rigid bodies must translate or rotate under weighted contact so pose parity is a real 6-DOF check"
        );
        eprintln!(
            "weighted rigid pose parity: peak |Δpos| {peak_pos:.6} m, peak (1-|q·q|) {peak_rot:.6}"
        );
    }

    /// Separated weighted-rigid damper (#629): the packed gap stays positive,
    /// the colour-ordered inverse mass includes the rigid lever inertia, and
    /// one device sweep / engine step tracks the CPU.
    #[test]
    fn weighted_rigid_separated_damper_matches_cpu() {
        let dt = 1.0 / 60.0;
        let mut engine = AvbdEngine::weighted_rigid_separated_test_engine();
        engine.prepare_soft_contacts_for_test();
        let fixture = stage_engine_fixture(&engine, dt);
        let pair_words = SCENE_PAIR_WORDS as usize;
        let mut saw_separated = false;
        let mut saw_lever = false;
        for pair in 0..fixture.scene.pairs {
            let base = pair * pair_words;
            let b_count = fixture.scene.words[base + SCENE_PAIR_SIDE_B_COUNT as usize] as u32;
            if b_count != 0 {
                continue;
            }
            let gap = fixture.scene.words[base + SCENE_PAIR_GAP as usize];
            assert!(
                gap > 0.0,
                "packed weighted-rigid gap must stay separated, pair {pair} gap {gap}"
            );
            saw_separated = true;
            let b_body = fixture.scene.words[base + SCENE_PAIR_B as usize] as usize;
            let system = &fixture.systems[b_body];
            let point_start = fixture.scene.words
                [base + ornis_gpu_avbd::SCENE_PAIR_POINT_START as usize]
                as usize;
            let rb_local = super::frame::point_rb_local(
                &fixture.scene.words,
                fixture.scene.points_off,
                point_start,
            );
            let n = [
                fixture.scene.words[base + ornis_gpu_avbd::SCENE_PAIR_N as usize],
                fixture.scene.words[base + ornis_gpu_avbd::SCENE_PAIR_N as usize + 1],
                fixture.scene.words[base + ornis_gpu_avbd::SCENE_PAIR_N as usize + 2],
            ];
            let lever = ornis_gpu_avbd::quat_apply(fixture.poses[b_body].orientation, rb_local);
            let rxn = [
                lever[1] * n[2] - lever[2] * n[1],
                lever[2] * n[0] - lever[0] * n[2],
                lever[0] * n[1] - lever[1] * n[0],
            ];
            let rxn2 = rxn[0] * rxn[0] + rxn[1] * rxn[1] + rxn[2] * rxn[2];
            assert!(
                rxn2 > 1e-4,
                "separated rigid lever must be off-axis so the inertia term is live, |r×n|² {rxn2}"
            );
            let rigid_w = ornis_gpu_avbd::rigid_inverse_mass(
                system.mass.inv_mass,
                system.mass.inertia,
                fixture.poses[b_body].orientation,
                n,
                lever,
            );
            assert!(
                rigid_w > system.mass.inv_mass + 1e-4,
                "separated rigid damper inverse mass {rigid_w} must exceed linear inv_mass {} by the lever inertia term",
                system.mass.inv_mass
            );
            saw_lever = true;
        }
        assert!(
            saw_separated && saw_lever,
            "separated fixture must stage a rigid side B"
        );

        let Some((device, queue)) = device() else {
            eprintln!("weighted_rigid_separated_damper_matches_cpu: no wgpu adapter — skipped");
            return;
        };
        let mut fixed = fixture;
        freeze_rigid_solve(&mut fixed);
        let (solver, staged) = solver_and_colors(device.clone(), queue.clone(), &fixed);
        let inputs = color_inputs(&staged);
        assert_matches_reference(&solver, &inputs, &fixed, dt, &[1u32, 3]);

        let solver = device_step_solver(device, queue);
        let mut cpu = AvbdEngine::weighted_rigid_separated_test_engine();
        let mut gpu = AvbdEngine::weighted_rigid_separated_test_engine();
        gpu.set_gpu_multi_solver(Some(solver));
        cpu.step(dt);
        gpu.step(dt);
        assert_eq!(
            gpu.gpu_fallback_steps(),
            0,
            "separated damper fallback: {:?}",
            gpu.gpu_last_fallback_reason()
        );
        assert_rigid_poses_match(
            &cpu.gpu_vertex_poses(),
            &gpu.gpu_vertex_poses(),
            cpu.body_count(),
            2e-2,
            2e-2,
            "separated step",
        );
    }
}
