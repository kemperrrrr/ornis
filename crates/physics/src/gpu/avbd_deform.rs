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
    } = input;
    if systems.len() != poses.len() || systems.len() != colors.len() {
        return None;
    }
    let ranges = particle_scene_ranges(systems, scene)?;
    let color_count = colors.iter().max().map(|max| max + 1)?;
    let sweep = Sweep {
        systems,
        points_off: scene.points_off,
        elements_off: scene.elements_off,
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
    } = input;
    if systems.len() != poses.len() {
        return None;
    }
    particle_scene_ranges(systems, scene)?;
    let sweep = Sweep {
        systems,
        points_off: scene.points_off,
        elements_off: scene.elements_off,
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
) -> Option<SceneRanges> {
    if scene.joints != 0 || !systems.iter().all(GpuAvbdMultiSystem::is_particle) {
        return None;
    }
    Some(SceneRanges {
        pairs: pair_ranges(systems, scene)?,
        elements: element::element_ranges(systems, scene)?,
    })
}

/// Incident pair records per vertex, in ascending record order.
fn pair_ranges(systems: &[GpuAvbdMultiSystem], scene: &GpuContactScene) -> Option<Vec<Vec<usize>>> {
    let mut ranges = vec![Vec::new(); systems.len()];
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
        let point_start = exact(SCENE_PAIR_POINT_START as usize)? as usize;
        let point_count = exact(SCENE_PAIR_POINT_COUNT as usize)? as usize;
        if a >= systems.len() || b >= systems.len() {
            return None;
        }
        let points_end = point_start.checked_add(point_count)?;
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
        ranges[a].push(pair);
        ranges[b].push(pair);
    }
    Some(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avbd::{AvbdEngine, ClothDesc, DeformableBody, TetDesc};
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
        SCENE_POINT_LAM, SCENE_POINT_PEN, element_rows, element_vertex,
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
        }
    }

    /// Per-colour staged systems: only the colour's vertices keep their solve
    /// gate and pair range, exactly like `AvbdEngine::gpu_stage_colours`
    /// followed by `attach_scene_ranges`.
    fn staged_colors(
        systems: &[GpuAvbdMultiSystem],
        scene: &GpuContactScene,
        colors: &[usize],
    ) -> Vec<StagedColor> {
        let color_count = colors.iter().max().map(|max| max + 1).unwrap_or(0);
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
                (staged, Vec::new())
            })
            .collect()
    }

    /// Device solver for a fixture scene plus its staged colour list.
    fn solver_and_colors(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        systems: &[GpuAvbdMultiSystem],
        scene: &GpuContactScene,
        colors: &[usize],
    ) -> (WgpuAvbdMultiSolver, Vec<StagedColor>) {
        let solver = WgpuAvbdMultiSolver::new_with_scene_capacity(
            device,
            queue,
            systems.len().max(1),
            8,
            scene.words.len(),
        )
        .expect("multi solver");
        (solver, staged_colors(systems, scene, colors))
    }

    /// Report a fixture's colour count (asserting at least `minimum`), build
    /// its device solver and stage every populated colour.
    fn colour_stage(
        device: std::sync::Arc<wgpu::Device>,
        queue: std::sync::Arc<wgpu::Queue>,
        fixture: &Fixture,
        label: &str,
        minimum: usize,
    ) -> (WgpuAvbdMultiSolver, Vec<StagedColor>) {
        let colour_count = fixture.colors.iter().max().map(|max| max + 1).unwrap_or(0);
        eprintln!(
            "{label}: {} elements over {} vertices, {colour_count} colours",
            fixture.scene.elements,
            fixture.systems.len()
        );
        assert!(
            colour_count >= minimum,
            "{label} needs at least {minimum} colours, got {colour_count}"
        );
        solver_and_colors(
            device,
            queue,
            &fixture.systems,
            &fixture.scene,
            &fixture.colors,
        )
    }

    /// One staged reference scene: vertex records, live poses, packed contacts
    /// and elements, colour assignment and solve gates.
    struct Fixture {
        systems: Vec<GpuAvbdMultiSystem>,
        poses: Vec<GpuAvbdPose>,
        scene: GpuContactScene,
        colors: Vec<usize>,
        active: Vec<bool>,
    }

    /// One staged colour: systems plus compatibility rows.
    type StagedColor = (Vec<GpuAvbdMultiSystem>, Vec<crate::gpu::GpuAvbdRow>);

    /// Colour inputs of a staged colour list.
    fn color_inputs<'a>(staged: &'a [StagedColor]) -> Vec<GpuAvbdColorInput<'a>> {
        staged
            .iter()
            .map(|(systems, rows)| GpuAvbdColorInput::new(systems, rows))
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
        minimum_colours: usize,
    ) {
        let Some((device, queue)) = device() else {
            eprintln!("{test}: no wgpu adapter — skipped");
            return;
        };
        let fixture = fixture();
        let (solver, staged) = colour_stage(device, queue, &fixture, label, minimum_colours);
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
        let (scene, _, _) = engine.gpu_contact_scene().expect("cloth scene stages");
        let systems = engine.gpu_avbd_inertial_systems(1.0 / 60.0);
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
        }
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
        let (scene, _, _) = engine.gpu_contact_scene().expect("tet scene stages");
        let systems = engine.gpu_avbd_inertial_systems(1.0 / 60.0);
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
        }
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
        let (solver, staged) = solver_and_colors(
            device,
            queue,
            &fixture.systems,
            &fixture.scene,
            &fixture.colors,
        );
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
            3,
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
            4,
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
        let (solver, staged) = solver_and_colors(
            device,
            queue,
            &fixture.systems,
            &fixture.scene,
            &fixture.colors,
        );
        let inputs = color_inputs(&staged);
        // Dual parity in isolation: the poses are inputs, identical on both
        // sides, so any difference is the update formula itself.
        let reference = avbd_deform_reference_dual(AvbdDeformScene {
            systems: &fixture.systems,
            poses: &fixture.poses,
            scene: &fixture.scene,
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
}
