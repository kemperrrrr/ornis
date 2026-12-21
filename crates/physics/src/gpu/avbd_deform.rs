//! CPU colour-ordered reference sweep for the unified AVBD vertex roster
//! (#350 M0).
//!
//! Mirrors `cs_main_multi` + `cs_main_scene_dual` for the M0 particle subset:
//! every vertex is a deformable particle (`dof_kind = PARTICLE`), contacts are
//! the packed sphere pairs, no joint or element records are staged. The sweep
//! runs the same sequence the device encodes: for every solver iteration, the
//! colours in order (vertices ascending inside a colour), then one dual pass
//! over the packed point ranges.
//!
//! A particle row is linear-only, so the reference assembles just the
//! top-left `3×3` the kernel solves and shares [`solve_3x3`] with it; the
//! contact force projection ([`contact_force`]) is the same function the
//! kernel calls. Orientation is never integrated.
//!
//! Anything outside the M0 particle subset (a rigid vertex, joint records,
//! element records, rolling/torsion coefficients) makes the sweep return
//! `None`: it is a reference for the ported path, not a second full solver.

use ornis_gpu_avbd::{
    ALPHA, C_EPS, MARGIN, PENALTY_MAX, SCENE_PAIR_A, SCENE_PAIR_B, SCENE_PAIR_POINT_COUNT,
    SCENE_PAIR_POINT_START, SCENE_PAIR_WORDS, SCENE_POINT_LAM, SCENE_POINT_PEN, SCENE_POINT_WORDS,
    contact_force, hessian_lin, solve_3x3,
};

use super::{GpuAvbdMultiSystem, GpuAvbdPose, GpuContactScene};

mod dual;
mod frame;

use frame::{ContactFrame, LinearRow, dot3, pos0_of, put, row_live, stamp, vec3_at};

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

/// One packed contact side resolved for the sweeping vertex.
struct PairSide {
    sign: f32,
    frame: ContactFrame,
    point_start: usize,
    point_count: usize,
    /// Step displacement of side A minus side B (zero spin on particles).
    delta: [f32; 3],
    inv_mass_sum: f32,
    a_vel: [f32; 3],
    b_vel: [f32; 3],
}

/// Shared inputs of one reference sweep: the staged vertex records and the
/// scene offsets. Scene words are passed per call because the dual pass
/// mutates them.
struct Sweep<'a> {
    systems: &'a [GpuAvbdMultiSystem],
    points_off: usize,
    dt: f32,
}

impl Sweep<'_> {
    /// Resolve pair `pair` for `vertex`, or `None` when it names another body.
    fn pair_side(
        &self,
        words: &[f32],
        poses: &[GpuAvbdPose],
        pair: usize,
        vertex: usize,
    ) -> Option<PairSide> {
        let base = pair * SCENE_PAIR_WORDS as usize;
        let a = words[base + SCENE_PAIR_A as usize] as u32 as usize;
        let other = words[base + SCENE_PAIR_B as usize] as u32 as usize;
        let is_a = a == vertex;
        if !is_a && other != vertex {
            return None;
        }
        let (a_pos, b_pos, a_pos0, b_pos0, a_vel, b_vel) = if is_a {
            (
                poses[vertex].position,
                poses[other].position,
                pos0_of(&self.systems[vertex]),
                pos0_of(&self.systems[other]),
                self.systems[vertex].state.velocity,
                self.systems[other].state.velocity,
            )
        } else {
            (
                poses[other].position,
                poses[vertex].position,
                pos0_of(&self.systems[other]),
                pos0_of(&self.systems[vertex]),
                self.systems[other].state.velocity,
                self.systems[vertex].state.velocity,
            )
        };
        Some(PairSide {
            sign: if is_a { 1.0 } else { -1.0 },
            frame: ContactFrame::load(words, base),
            point_start: words[base + SCENE_PAIR_POINT_START as usize] as u32 as usize,
            point_count: words[base + SCENE_PAIR_POINT_COUNT as usize] as u32 as usize,
            delta: [
                (a_pos[0] - a_pos0[0]) - (b_pos[0] - b_pos0[0]),
                (a_pos[1] - a_pos0[1]) - (b_pos[1] - b_pos0[1]),
                (a_pos[2] - a_pos0[2]) - (b_pos[2] - b_pos0[2]),
            ],
            inv_mass_sum: self.systems[a].mass.inv_mass + self.systems[other].mass.inv_mass,
            a_vel,
            b_vel,
        })
    }

    /// Stamp one point's rows into the 3×3 block of the sweeping vertex.
    fn stamp_point(
        &self,
        h: &mut [f32; DOF * DOF],
        b: &mut [f32; DOF],
        words: &[f32],
        side: &PairSide,
        point: usize,
    ) {
        let frame = &side.frame;
        let point_base = self.points_off + (side.point_start + point) * SCENE_POINT_WORDS as usize;
        let lam = vec3_at(words, point_base + SCENE_POINT_LAM as usize);
        let pen = vec3_at(words, point_base + SCENE_POINT_PEN as usize);
        let touching = frame.gap <= 0.0;
        let c0 = if touching { frame.gap + MARGIN } else { 0.0 };
        let cn = c0 * (1.0 - ALPHA) + dot3(frame.n, side.delta);
        let base_row = LinearRow {
            axis: frame.n,
            sign: side.sign,
            pen: 0.0,
            force: 0.0,
        };
        if !touching {
            // Separated damper, mirroring the kernel's imminence gate and
            // reduced-mass stiffness.
            let approach = dot3(
                [
                    side.b_vel[0] - side.a_vel[0],
                    side.b_vel[1] - side.a_vel[1],
                    side.b_vel[2] - side.a_vel[2],
                ],
                frame.n,
            )
            .max(0.0);
            if frame.gap - approach * self.dt <= 0.0
                && cn.abs() >= C_EPS
                && side.inv_mass_sum > VEC_EPS
            {
                let npts = (side.point_count as f32).max(1.0);
                let m_red = 1.0 / side.inv_mass_sum;
                let pen_d = (2.0 * m_red / (self.dt * self.dt) / npts).min(PENALTY_MAX);
                let f_d = (pen_d * cn).min(0.0);
                stamp(
                    h,
                    b,
                    LinearRow {
                        pen: pen_d,
                        force: f_d,
                        ..base_row
                    },
                );
            }
            return;
        }
        let ct1 = dot3(frame.t1, side.delta);
        let ct2 = dot3(frame.t2, side.delta);
        let f = contact_force(cn, pen, lam, [ct1, ct2], frame.mu);
        for (axis, live, pen, force) in [
            (frame.n, row_live(cn, f[0]), pen[0], f[0]),
            (frame.t1, row_live(ct1, f[1]), pen[1], f[1]),
            (frame.t2, row_live(ct2, f[2]), pen[2], f[2]),
        ] {
            if live {
                stamp(
                    h,
                    b,
                    LinearRow {
                        axis,
                        pen,
                        force,
                        ..base_row
                    },
                );
            }
        }
    }

    /// One vertex's primal solve.
    fn solve_vertex(
        &self,
        words: &[f32],
        poses: &mut [GpuAvbdPose],
        pairs: &[usize],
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
/// Returns `None` for a roster outside the M0 particle subset: a non-particle
/// vertex, joint or element records, rolling/torsion coefficients, or
/// malformed indices.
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
                sweep.solve_vertex(&words, &mut poses, &ranges[vertex], vertex);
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

/// One dual pass on the host, mirroring `cs_main_scene_dual` for the M0
/// particle subset. Poses are inputs here, so a dual-only comparison against
/// the device sees no primal divergence.
///
/// Returns the updated packed scene words, or `None` for a roster outside the
/// M0 particle subset (see [`avbd_deform_reference_sweep`]).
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
        dt: 0.0,
    };
    let mut words = scene.words.clone();
    for pair in 0..scene.pairs {
        sweep.dual_pair(&mut words, poses, pair);
    }
    Some(words)
}

/// Validate the M0 particle subset and return each vertex's incident pair
/// indices in ascending record order.
fn particle_scene_ranges(
    systems: &[GpuAvbdMultiSystem],
    scene: &GpuContactScene,
) -> Option<Vec<Vec<usize>>> {
    if scene.joints != 0 || scene.elements != 0 {
        return None;
    }
    if !systems.iter().all(GpuAvbdMultiSystem::is_particle) {
        return None;
    }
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
    use crate::gpu::{
        GpuAvbdColorInput, GpuAvbdColoring, GpuAvbdEdge, GpuContactPair, GpuContactPoint,
        MULTI_REQUIRED_STORAGE_BUFFERS, WgpuAvbdMultiSolver,
    };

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
    fn chain_fixture() -> (
        Vec<GpuAvbdMultiSystem>,
        Vec<GpuAvbdPose>,
        GpuContactScene,
        Vec<usize>,
        Vec<bool>,
    ) {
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
        let colors = coloring.colors().to_vec();
        let active = vec![true; positions.len()];
        (systems, poses, scene, colors, active)
    }

    /// Per-colour staged systems: only the colour's vertices keep their solve
    /// gate and pair range, exactly like `AvbdEngine::gpu_stage_colours`
    /// followed by `attach_scene_ranges`.
    fn staged_colors(
        systems: &[GpuAvbdMultiSystem],
        scene: &GpuContactScene,
        colors: &[usize],
    ) -> Vec<(Vec<GpuAvbdMultiSystem>, Vec<crate::gpu::GpuAvbdRow>)> {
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

    /// Device vs CPU colour-ordered reference on a particle-only sphere
    /// contact scene: packed duals and poses must agree within device float
    /// tolerance (never bit-identical by promise).
    #[test]
    fn particle_sphere_contacts_match_the_colour_ordered_reference() {
        let Some((device, queue)) = device() else {
            eprintln!(
                "particle_sphere_contacts_match_the_colour_ordered_reference: no wgpu adapter — skipped"
            );
            return;
        };
        let dt = 1.0 / 60.0;
        let (systems, poses, scene, colors, active) = chain_fixture();
        assert_eq!(
            colors.iter().max().copied().unwrap_or(0) + 1,
            2,
            "chain is 2-colourable"
        );
        let solver =
            WgpuAvbdMultiSolver::new_with_scene_capacity(device, queue, 8, 8, scene.words.len())
                .expect("multi solver");
        let staged = staged_colors(&systems, &scene, &colors);
        let inputs: Vec<GpuAvbdColorInput<'_>> = staged
            .iter()
            .map(|(systems, rows)| GpuAvbdColorInput::new(systems, rows))
            .collect();
        let run = |iterations: u32| {
            // Re-uploading resets the packed dual state between runs.
            let scene_id = solver.upload_scene(&scene).expect("scene upload");
            let mut particles = poses.clone();
            let readback = solver
                .sweep_color_iterations_vertices(
                    &mut [],
                    &mut particles,
                    &poses,
                    &inputs,
                    scene_id,
                    &active,
                    dt,
                    iterations,
                )
                .expect("device sweep");
            (particles, readback)
        };
        // Dual parity in isolation: the poses are inputs, identical on both
        // sides, so any difference is the update formula itself.
        let reference = avbd_deform_reference_dual(AvbdDeformScene {
            systems: &systems,
            poses: &poses,
            scene: &scene,
        })
        .expect("particle subset");
        solver.upload(&systems, &[]).expect("systems upload");
        solver.upload_poses(&poses);
        let scene_id = solver.upload_scene(&scene).expect("scene upload");
        solver.dual_update_scene(scene_id).expect("device dual");
        let readback = solver.download_scene(scene_id).expect("dual readback");
        let point_words = SCENE_POINT_WORDS as usize;
        for point in 0..scene.points {
            let base = scene.points_off + point * point_words;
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
        for iterations in [1u32, 4] {
            let reference = avbd_deform_reference_sweep(
                AvbdDeformScene {
                    systems: &systems,
                    poses: &poses,
                    scene: &scene,
                },
                &colors,
                iterations,
                dt,
            )
            .expect("particle subset");
            let (particles, _) = run(iterations);
            assert_poses_match(&particles, &reference.poses);
        }
    }
}
