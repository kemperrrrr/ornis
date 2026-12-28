//! Contact tests for the AVBD deformables (issue #349): separation,
//! vertex-triangle, particle-rigid, friction, drape, determinism and cost.

use std::collections::HashSet;

use glam::Vec3;

use super::super::builder::{ClothDesc, TetDesc};
use super::super::{DeformHandle, DeformableBody};
#[cfg(feature = "gpu")]
use super::SoftContact;
use super::geometry::closest_point_triangle;
use crate::AvbdEngine;
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_xpbd::soft::ClothPin;

/// One solver step at the engine's tuned fixed step.
const H: f32 = 1.0 / 60.0;

fn step_n(engine: &mut AvbdEngine, steps: usize) {
    for _ in 0..steps {
        engine.step(H);
    }
}

fn positions(engine: &AvbdEngine, handle: DeformHandle) -> Vec<Vec3> {
    engine.deformable(handle).unwrap().positions()
}

/// Center of mass of a deformable body.
fn center_of_mass(engine: &AvbdEngine, handle: DeformHandle) -> Vec3 {
    let body = engine.deformable(handle).unwrap();
    let sum: Vec3 = body.positions().iter().sum();
    sum / body.particle_count().max(1) as f32
}

/// Two free overlapping particles separate to their contact diameter.
#[test]
fn particle_pair_separates_to_contact_distance() {
    let mut body = DeformableBody::empty();
    body.push_particle(Vec3::ZERO, 1.0);
    body.push_particle(Vec3::new(0.01, 0.0, 0.0), 1.0);
    body.contact_radius = 0.05;
    body.friction = 0.0;
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let handle = engine.add_deformable(body);
    step_n(&mut engine, 240);
    let p = positions(&engine, handle);
    let dist = (p[0] - p[1]).length();
    assert!(dist > 0.08, "separated to {dist}, want near 0.1");
    assert!(dist.is_finite());
}

/// A free particle below a cloth triangle is pushed out to the contact
/// radius on its own side of the sheet.
#[test]
fn vertex_triangle_pushes_vertex_out() {
    let mut body = DeformableBody::cloth_grid(ClothDesc::new(Vec3::ZERO, 2, 2));
    body.contact_radius = 0.02;
    body.friction = 0.0;
    // A fifth, element-free particle just below the sheet's plane.
    body.push_particle(Vec3::new(0.05, -0.05, -0.005), 1.0);
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let handle = engine.add_deformable(body);
    step_n(&mut engine, 120);
    let p = positions(&engine, handle);
    let tri = [p[0], p[2], p[3]];
    let (q, _) = closest_point_triangle(p[4], tri[0], tri[1], tri[2]);
    let dist = (p[4] - q).length();
    assert!(dist > 0.015, "vertex {dist} from the sheet, want near 0.02");
    assert!(p.iter().all(|q| q.is_finite()));
}

/// A particle falling onto a static sphere rests one sphere radius plus one
/// particle radius above its center and never enters it.
#[test]
fn particle_rigid_contact_rests_on_sphere() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    engine.add_body(RigidBody::new_sphere(Vec3::ZERO, 0.5, 0.0));
    let mut body = DeformableBody::empty();
    body.push_particle(Vec3::new(0.0, 1.0, 0.0), 1.0);
    body.contact_radius = 0.05;
    body.friction = 0.0;
    let handle = engine.add_deformable(body);
    step_n(&mut engine, 180);
    let y = engine.deformable(handle).unwrap().position(0).unwrap().y;
    assert!(y > 0.5, "particle entered the sphere: y = {y}");
    assert!((y - 0.55).abs() < 0.02, "rest height {y}, want ~0.55");
}

/// A particle falling onto a dynamic box pushes it (the rigid side of the
/// contact row is stamped, not just the particle side) and stays outside.
#[test]
fn particle_pushes_dynamic_rigid_body() {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let box_h = engine.add_body(RigidBody::new_box(Vec3::ZERO, Vec3::splat(0.5), 1.0));
    let mut body = DeformableBody::empty();
    body.push_particle(Vec3::new(0.0, 0.8, 0.0), 1.0);
    body.contact_radius = 0.05;
    body.friction = 0.0;
    let p = engine.add_deformable(body);
    engine
        .deformable_mut(p)
        .unwrap()
        .set_velocity(0, Vec3::new(0.0, -5.0, 0.0));
    step_n(&mut engine, 30);
    let box_pos = engine.get_body(box_h).unwrap().position;
    assert!(box_pos.y < -0.01, "dynamic box not pushed: {box_pos}");
    let y = engine.deformable(p).unwrap().position(0).unwrap().y;
    assert!(
        y > box_pos.y + 0.45,
        "particle passed through the box: {y} vs {box_pos}"
    );
}

/// Cloth pressed against a vertical wall by a sideways gravity component:
/// friction removes the downward slide compared with the same scene at zero
/// friction.
#[test]
fn friction_slows_sliding_cloth() {
    fn drop_distance(mu: f32) -> f32 {
        // Gravity pushes the sheet into the wall (-Z) and down (-Y): an
        // effective incline where friction can only act once touching. The
        // sideways pull is above gravity, so a gripped sheet sticks.
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, -20.0));
        let mut wall = RigidBody::new_box(Vec3::new(0.0, 0.0, -0.1), Vec3::new(3.0, 3.0, 0.1), 0.0);
        wall.friction = mu;
        engine.add_body(wall);
        let mut cloth =
            DeformableBody::cloth_grid(ClothDesc::new(Vec3::new(-0.25, 0.4, 0.05), 6, 6));
        cloth.contact_radius = 0.02;
        cloth.friction = mu;
        let handle = engine.add_deformable(cloth);
        let y0 = center_of_mass(&engine, handle).y;
        step_n(&mut engine, 60);
        y0 - center_of_mass(&engine, handle).y
    }
    let free = drop_distance(0.0);
    let grip = drop_distance(1.0);
    assert!(free > 0.5, "frictionless cloth barely fell: {free}");
    assert!(
        grip < free * 0.75,
        "friction did not slow the cloth: {grip} vs {free}"
    );
}

/// Edge-edge: two parallel triangles whose edges cross in projection are
/// pushed apart along the crossing normal by the EE rows.
#[test]
fn edge_edge_contact_separates_crossing_triangles() {
    let mut body = DeformableBody::empty();
    for p in [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.2, 0.0, 0.0),
        Vec3::new(0.0, 0.2, 0.0),
        Vec3::new(0.1, -0.1, 0.01),
        Vec3::new(0.1, 0.1, 0.01),
        Vec3::new(-0.1, 0.1, 0.01),
    ] {
        body.push_particle(p, 1.0);
    }
    body.faces = vec![[0, 1, 2], [3, 4, 5]];
    body.contact_radius = 0.02;
    body.friction = 0.0;
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let handle = engine.add_deformable(body);
    engine.step(H);
    assert!(
        engine
            .soft_contacts
            .iter()
            .any(|c| matches!(c.key, super::ContactKey::EdgeEdge(..))),
        "no edge-edge contact generated"
    );
    step_n(&mut engine, 240);
    let p = positions(&engine, handle);
    let a_z = p[0..3]
        .iter()
        .map(|q| q.z)
        .fold(f32::NEG_INFINITY, f32::max);
    let b_z = p[3..6].iter().map(|q| q.z).fold(f32::INFINITY, f32::min);
    assert!(b_z > a_z + 0.03, "triangles not separated: {a_z} vs {b_z}");
}

/// A pinned sheet hangs, stays finite and bounded, and actually drapes.
#[test]
fn pinned_cloth_drapes_without_exploding() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let cloth = DeformableBody::cloth_grid(ClothDesc {
        bending: 1.0e-3,
        pin: ClothPin::TopRow,
        ..ClothDesc::new(Vec3::ZERO, 8, 8)
    });
    let pins: Vec<Vec3> = (0..8).map(|i| cloth.position(i).unwrap()).collect();
    let handle = engine.add_deformable(cloth);
    step_n(&mut engine, 120);
    let body = engine.deformable(handle).unwrap();
    for (i, pin) in pins.iter().enumerate() {
        assert_eq!(body.position(i).unwrap(), *pin, "pin {i} moved");
    }
    assert!(body.positions().iter().all(|p| p.is_finite()));
    assert!(body.velocities().iter().all(|v| v.length() < 50.0));
    // The bottom row fell: the sheet draped instead of staying at rest.
    assert!(body.position(8 * 7).unwrap().y < -0.3);
}

/// Cloth folded back over itself: the layers must stay on their own sides
/// (no vertex-triangle crossing) for the whole run.
#[test]
fn folded_cloth_self_collides_without_crossing() {
    // Gravity along -Z presses the folded half onto the pinned half, so a
    // missed contact would push a vertex straight through a triangle.
    let mut engine = AvbdEngine::new(Vec3::new(0.0, 0.0, -9.81));
    let mut cloth = DeformableBody::cloth_grid(ClothDesc {
        bending: 1.0e-3,
        ..ClothDesc::new(Vec3::ZERO, 6, 10)
    });
    cloth.contact_radius = 0.02;
    cloth.friction = 0.3;
    fold_rows(&mut cloth, 6, 10, 5, 0.03);
    for i in 0..30 {
        cloth.pin(i);
    }
    let handle = engine.add_deformable(cloth);
    let mut tracker = CrossingTracker::new(engine.deformable(handle).unwrap());
    let mut contacts = 0usize;
    for _ in 0..120 {
        engine.step(H);
        contacts = contacts.max(engine.soft_contacts.len());
        tracker.update(engine.deformable(handle).unwrap());
    }
    assert_eq!(tracker.crossings, 0, "cloth crossed itself");
    assert!(contacts > 0, "no contact was ever generated");
    assert!(
        tracker.min_abs > 0.012,
        "the layers collapsed to {}",
        tracker.min_abs
    );
    let body = engine.deformable(handle).unwrap();
    assert!(body.positions().iter().all(|p| p.is_finite()));
}

/// Mirror the second half of a `cols x rows` sheet over the first half,
/// offset along Z, so the two layers overlap and press under gravity.
fn fold_rows(body: &mut DeformableBody, cols: usize, rows: usize, fold: usize, offset: f32) {
    for r in fold..rows {
        let mirror = rows - 1 - r;
        for c in 0..cols {
            let i = r * cols + c;
            let j = mirror * cols + c;
            let p = body.position(j).unwrap() + Vec3::new(0.0, 0.0, offset);
            body.set_position(i, p);
        }
    }
}

/// Same scene twice: bit-for-bit identical particle positions.
#[test]
fn contact_scene_is_deterministic() {
    fn run() -> Vec<Vec3> {
        let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
        let mut cloth =
            DeformableBody::cloth_grid(ClothDesc::new(Vec3::new(-0.3, 0.2, -0.3), 6, 6));
        cloth.contact_radius = 0.02;
        let handle = engine.add_deformable(cloth);
        step_n(&mut engine, 60);
        positions(&engine, handle)
    }
    assert_eq!(run(), run());
}

/// Tet solid dropped on a box: contacts hold the surface, the volume stays
/// positive (no inversion through the floor) and nothing goes NaN.
#[test]
fn tet_cube_rests_on_rigid_box_without_inversion() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut floor = RigidBody::new_box(Vec3::new(0.0, -0.5, 0.0), Vec3::new(2.0, 0.1, 2.0), 0.0);
    floor.friction = 0.5;
    engine.add_body(floor);
    let cube = DeformableBody::tet_cube(TetDesc::new(Vec3::new(-0.2, 0.2, -0.2), 0.4, 2));
    let handle = engine.add_deformable(cube);
    step_n(&mut engine, 120);
    let body = engine.deformable(handle).unwrap();
    // Floor top is y = -0.4: no tet vertex may pass below it.
    assert!(
        body.positions().iter().all(|p| p.y > -0.42),
        "tet went through the floor: {:?}",
        body.positions()
            .iter()
            .map(|p| p.y)
            .fold(f32::INFINITY, f32::min)
    );
    assert!(
        body.volume() > 0.0,
        "tet volume inverted: {}",
        body.volume()
    );
    assert!(body.positions().iter().all(|p| p.is_finite()));
}

/// Two cloth bodies: an upper sheet pressed onto a pinned lower one must not
/// pass through it (cross-body vertex-triangle through the flat snapshot).
#[test]
fn cloth_layers_do_not_pass_through_each_other() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, 0.0, -9.81));
    let mut lower = DeformableBody::cloth_grid(ClothDesc::new(Vec3::ZERO, 6, 6));
    for i in 0..lower.particle_count() {
        lower.pin(i);
    }
    let lower_h = engine.add_deformable(lower);
    let mut upper = DeformableBody::cloth_grid(ClothDesc::new(Vec3::new(0.05, -0.05, 0.05), 5, 5));
    upper.contact_radius = 0.02;
    upper.friction = 0.3;
    let upper_h = engine.add_deformable(upper);
    step_n(&mut engine, 120);
    let low = positions(&engine, lower_h);
    let up = positions(&engine, upper_h);
    let low_max = low.iter().map(|p| p.z).fold(f32::NEG_INFINITY, f32::max);
    let up_min = up.iter().map(|p| p.z).fold(f32::INFINITY, f32::min);
    assert!(
        up_min > low_max - 0.005,
        "layers interpenetrated: upper {up_min}, lower {low_max}"
    );
    assert!(up.iter().chain(&low).all(|p| p.is_finite()));
}

/// Cost sanity: a few thousand particles step in bounded time.
#[test]
fn large_cloth_step_stays_within_budget() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let cloth = DeformableBody::cloth_grid(ClothDesc::new(Vec3::ZERO, 48, 48));
    engine.add_deformable(cloth);
    let start = std::time::Instant::now();
    step_n(&mut engine, 3);
    let elapsed = start.elapsed();
    assert!(
        elapsed < std::time::Duration::from_secs(120),
        "48x48 cloth took {elapsed:?}"
    );
}

/// Vertex-triangle crossing counter over a cloth's collision faces.
///
/// A pair is "inside" when the closest point is strictly inside the
/// triangle; a sign change of the plane distance between two inside frames
/// is one crossing. Topological neighbours (sharing an element) are skipped,
/// like the contact generator.
struct CrossingTracker {
    /// Previous plane distance per (particle, face), NaN when outside.
    prev: Vec<f32>,
    /// Pairs sharing an element.
    adjacent: HashSet<(u32, u32)>,
    /// Crossings seen so far.
    crossings: usize,
    /// Smallest |plane distance| seen for an inside pair.
    min_abs: f32,
}

/// One face under test: vertex indices, world points and plane normal.
struct FaceProbe<'a> {
    tri: &'a [u32; 3],
    p: [Vec3; 3],
    normal: Vec3,
}

impl CrossingTracker {
    fn new(body: &DeformableBody) -> Self {
        let mut adjacent = HashSet::new();
        for element in &body.elements {
            let verts = element.vertices();
            for (a, &va) in verts.iter().enumerate() {
                for &vb in &verts[a + 1..] {
                    adjacent.insert((va.min(vb), va.max(vb)));
                }
            }
        }
        Self {
            prev: vec![f32::NAN; body.particle_count() * body.faces.len()],
            adjacent,
            crossings: 0,
            min_abs: f32::INFINITY,
        }
    }

    fn update(&mut self, body: &DeformableBody) {
        let faces = body.faces.len();
        for (fi, tri) in body.faces.iter().enumerate() {
            let p = tri.map(|i| body.positions[i as usize]);
            let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            if normal == Vec3::ZERO {
                continue;
            }
            for vi in 0..body.particle_count() {
                let face = FaceProbe { tri, p, normal };
                self.probe(vi, fi, faces, face, &body.positions);
            }
        }
    }

    /// One (particle, face) pair: skip neighbours, then count a plane-sign
    /// change between inside frames.
    fn probe(
        &mut self,
        vi: usize,
        fi: usize,
        faces: usize,
        face: FaceProbe<'_>,
        positions: &[Vec3],
    ) {
        let FaceProbe { tri, p, normal } = face;
        if tri.contains(&(vi as u32)) {
            return;
        }
        if tri.iter().any(|t| {
            self.adjacent
                .contains(&((vi as u32).min(*t), (vi as u32).max(*t)))
        }) {
            return;
        }
        let slot = vi * faces + fi;
        let (_, w) = closest_point_triangle(positions[vi], p[0], p[1], p[2]);
        let inside = w.iter().all(|&x| x > 1.0e-3);
        let d = normal.dot(positions[vi] - p[0]);
        let prev = self.prev[slot];
        if inside {
            self.min_abs = self.min_abs.min(d.abs());
            if prev.is_finite() && prev * d < 0.0 {
                self.crossings += 1;
            }
        }
        self.prev[slot] = if inside { d } else { f32::NAN };
    }
}

/// The packed pair CSR assigns every participant exactly one incidence, the
/// same ownership the CPU contact CSR has: a legacy contact once per endpoint,
/// a weighted contact once per side entry (and the dual owner updates its
/// shared point once).
#[cfg(feature = "gpu")]
#[test]
fn packed_pair_csr_covers_each_participant_once() {
    let mut engine = AvbdEngine::new(Vec3::new(0.0, -9.81, 0.0));
    let mut cloth = DeformableBody::cloth_grid(ClothDesc {
        bending: 1.0e-3,
        ..ClothDesc::new(Vec3::ZERO, 6, 10)
    });
    cloth.contact_radius = 0.06;
    cloth.friction = 0.3;
    fold_rows(&mut cloth, 6, 10, 5, 0.03);
    engine.add_deformable(cloth);
    let mut tet = DeformableBody::tet_cube(TetDesc::new(Vec3::new(0.1, -0.2, 0.02), 0.25, 1));
    tet.contact_radius = 0.05;
    engine.add_deformable(tet);
    engine.step(H);
    let weighted = |c: &SoftContact| {
        c.na > 1
            || c.nb > 1
            || [&c.a, &c.b]
                .into_iter()
                .any(|side| side.iter().any(|entry| entry.w != 0.0 && entry.w != 1.0))
    };
    assert!(
        engine.soft_contacts.iter().any(weighted),
        "the mixed scene must carry a weighted contact"
    );
    let (_scene, ranges, _) = engine.gpu_contact_scene().expect("mixed scene");
    let mut expected = vec![0usize; engine.gpu_vertex_count()];
    for pair in &engine.pairs {
        expected[pair.a] += 1;
        expected[pair.b] += 1;
    }
    let base = engine.gpu_particle_base();
    let rigid = engine.bodies.len();
    for c in &engine.soft_contacts {
        if weighted(c) {
            let mut owners = HashSet::new();
            for (entries, len) in [(&c.a, c.na), (&c.b, c.nb)] {
                for entry in &entries[..len as usize] {
                    owners.insert(
                        rigid + base[entry.p.body as usize] as usize + entry.p.particle as usize,
                    );
                }
            }
            for owner in owners {
                expected[owner] += 1;
            }
        } else {
            for (entries, len) in [(&c.a, c.na), (&c.b, c.nb)] {
                for entry in &entries[..len as usize] {
                    expected[rigid
                        + base[entry.p.body as usize] as usize
                        + entry.p.particle as usize] += 1;
                }
            }
            if let Some(r) = c.rigid {
                expected[r.body as usize] += 1;
            }
        }
    }
    for (vertex, &(start, count)) in ranges.iter().enumerate() {
        assert_eq!(
            count as usize, expected[vertex],
            "vertex {vertex} owns {count} pair incidences at {start}, CPU shape expects {}",
            expected[vertex]
        );
    }
}
