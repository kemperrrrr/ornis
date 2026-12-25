//! Research-only pose-dependent selection from complete precomputed cuts.
//! Not a runtime algorithm or a floating-point-certified bound.

mod mixed_dag;
mod oracle64;
mod outward;
mod study;
use std::fmt::Write as _;
use std::io::Write as _;

use glam::{Mat4, Vec3};
use ornis_gltf::LoadedMesh;

use super::super::{positive_influences, sampled_poses, skin};
use super::surface::{self, Surface, Triangle};
use super::{mannequin, mannequin_fixtures};

/// A selected cut is an experimental result only; Source means rendering
/// the original, not a finest DAG cut whose coverage was merely assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Cut(usize),
    Source,
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    triangles: usize,
    bound: f64,
    uniform_level: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Assurance {
    /// Explicitly opt into an uncertified, research-only estimate.
    Experimental,
    /// No candidate is certified yet, so strict selection must use Source.
    Certified,
}

fn choose(candidates: &[Candidate], budget: f64, supported: bool, assurance: Assurance) -> Choice {
    if assurance == Assurance::Certified || !supported || !budget.is_finite() || budget < 0.0 {
        return Choice::Source;
    }
    candidates
        .iter()
        .enumerate()
        .filter(|(_, cut)| {
            cut.uniform_level
                && cut.triangles > 0
                && cut.bound.is_finite()
                && cut.bound >= 0.0
                && cut.bound <= budget
        })
        .min_by_key(|(index, cut)| (cut.triangles, *index))
        .map_or(Choice::Source, |(index, _)| Choice::Cut(index))
}

/// Each vertex chooses a vertex of one target triangle. Interpolation of
/// these three witnesses lies in that triangle, so in exact arithmetic the
/// distance of every source point to the target is at most the largest
/// vertex-to-witness distance. The f64 computation is NOT outward-rounded.
fn triangle_witness_bound(source: Triangle, target: Triangle) -> f64 {
    source
        .iter()
        .map(|point| {
            target
                .iter()
                .map(|witness| point.as_dvec3().distance(witness.as_dvec3()))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// The BVH chooses one target triangle near each source-face centroid; it
/// need not choose the optimal triangle for the witness bound to hold in
/// exact arithmetic. An invalid or overflowing BVH search refuses the cut.
fn directed_bound(source: &Surface, target: &Surface) -> Option<f64> {
    let mut bound = 0.0_f64;
    for &triangle in source.triangles() {
        let center = ((triangle[0].as_dvec3() + triangle[1].as_dvec3() + triangle[2].as_dvec3())
            / 3.0)
            .as_vec3();
        let witness = target.nearest_triangle(center)?;
        let value = triangle_witness_bound(triangle, witness);
        if !value.is_finite() {
            return None;
        }
        bound = bound.max(value);
    }
    Some(bound)
}

fn symmetric_bound(source: &Surface, target: &Surface) -> Option<(f64, f64)> {
    Some((
        directed_bound(source, target)?,
        directed_bound(target, source)?,
    ))
}

/// Smaller domain than runtime: exact finite CPU poses with nonnegative,
/// nonzero weights, valid positive joint indices and no morph targets.
fn supported(mesh: &LoadedMesh, palette: &[Mat4]) -> bool {
    let (Some(joints), Some(weights)) = (&mesh.joints, &mesh.weights) else {
        return false;
    };
    if !mesh.morph_targets.is_empty()
        || joints.len() != mesh.positions.len()
        || weights.len() != mesh.positions.len()
        || palette.is_empty()
        || palette.iter().any(|matrix| !matrix.is_finite())
        || mesh
            .positions
            .iter()
            .any(|p| !Vec3::from_array(*p).is_finite())
        || mesh.indices.is_empty()
        || !mesh.indices.len().is_multiple_of(3)
        || mesh
            .indices
            .iter()
            .any(|&index| index as usize >= mesh.positions.len())
    {
        return false;
    }
    joints
        .iter()
        .zip(weights)
        .all(|(&joint, &weight)| positive_influences(joint, weight, palette.len()).is_some())
}

fn report_fixture(
    mesh: &LoadedMesh,
    palette: &[Mat4],
    posed: &[Vec3],
    fixture: &super::Fixture<'_>,
    extent: f32,
) -> String {
    if !supported(mesh, palette) || posed.len() != mesh.positions.len() {
        return "fallback=unsupported".to_owned();
    }
    let Some(source) = Surface::try_new(&fixture.source, posed) else {
        return "fallback=invalid_source".to_owned();
    };
    let mut candidates = Vec::new();
    let mut detail = String::new();
    for (index, cut) in fixture.cuts.iter().enumerate() {
        let Some(target) = Surface::try_new(&cut.triangles, posed) else {
            candidates.push(Candidate {
                triangles: cut.triangles.len(),
                bound: f64::INFINITY,
                uniform_level: cut.levels.len() == 1,
            });
            write!(detail, " cut{index}(invalid)").unwrap();
            continue;
        };
        let pair = symmetric_bound(&source, &target);
        let forward = surface::measure(&source, &target);
        let reverse = surface::measure(&target, &source);
        let (a, b) = pair.unwrap_or((f64::INFINITY, f64::INFINITY));
        // Sample maxima are an independent check, not a proof of a bound.
        assert!(f64::from(forward.max) <= a + 1e-4);
        assert!(f64::from(reverse.max) <= b + 1e-4);
        candidates.push(Candidate {
            triangles: cut.triangles.len(),
            bound: a.max(b),
            uniform_level: cut.levels.len() == 1,
        });
        write!(
            detail,
            " cut{index}(tri={},witness={a:.6}/{b:.6},sample={:.6}/{:.6})",
            cut.triangles.len(),
            forward.max,
            reverse.max
        )
        .unwrap();
    }
    for fraction in [0.005, 0.01, 0.02, 0.05] {
        let budget = f64::from(extent) * fraction;
        write!(
            detail,
            " budget={budget:.6}:{:?}",
            choose(&candidates, budget, true, Assurance::Experimental)
        )
        .unwrap();
    }
    detail
}

#[test]
fn witness_bounds_cover_triangle_interior_and_both_directions() {
    let triangle = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let shifted = triangle.map(|point| point + 0.25 * Vec3::Z);
    let original = Surface::new(&[[0, 1, 2]], &triangle);
    let target = Surface::new(&[[0, 1, 2]], &shifted);
    let (a, b) = symmetric_bound(&original, &target).unwrap();
    assert!((a - 0.25).abs() < 1e-6 && (b - 0.25).abs() < 1e-6);
    for i in 0..11 {
        for j in 0..=10 - i {
            let u = i as f32 / 10.0;
            let v = j as f32 / 10.0;
            let point = triangle[0] * (1.0 - u - v) + triangle[1] * u + triangle[2] * v;
            // The selected vertex witnesses map this whole triangle onto
            // the translated triangle, not only its sampled vertices.
            let mapped = point + Vec3::Z * 0.25;
            assert!(f64::from(point.distance(mapped)) <= a + 1e-6);
        }
    }
}

#[test]
fn rounded_witness_is_not_a_certificate_at_the_budget_boundary() {
    // For binary64, this representable value is below the exact sqrt(3).
    // Compare squared integer significands, not rounded floating-point squares.
    let lower = f64::from_bits(0x3ffb_b67a_e858_4caa);
    let significand = u128::from((1_u64 << 52) | (lower.to_bits() & ((1_u64 << 52) - 1)));
    assert!(significand * significand < (3_u128 << 104));
    let observed = triangle_witness_bound([Vec3::ONE; 3], [Vec3::ZERO; 3]);
    assert_eq!(observed, lower);
    let candidate = Candidate {
        triangles: 1,
        bound: observed,
        uniform_level: true,
    };
    assert_eq!(
        choose(&[candidate], lower, true, Assurance::Experimental),
        Choice::Cut(0)
    );
    assert_eq!(
        choose(&[candidate], lower, true, Assurance::Certified),
        Choice::Source
    );
    // The real separation between (1,1,1) and (0,0,0) is sqrt(3),
    // so this estimated decision would exceed that exact budget. A strict
    // consumer must reject the uncertified estimate and render Source.
}

#[test]
fn selection_changes_with_pose_and_falls_back_on_invalid_inputs() {
    let source = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let same = Surface::new(&[[0, 1, 2]], &source);
    let moved = source.map(|p| p + 0.25 * Vec3::Z);
    let displaced = Surface::new(&[[0, 1, 2]], &moved);
    let safe = Candidate {
        triangles: 1,
        bound: symmetric_bound(&same, &same).unwrap().0,
        uniform_level: true,
    };
    let deformed = Candidate {
        bound: symmetric_bound(&same, &displaced).unwrap().0,
        ..safe
    };
    assert_eq!(
        choose(&[safe], 0.1, true, Assurance::Experimental),
        Choice::Cut(0)
    );
    assert_eq!(
        choose(&[deformed], 0.1, true, Assurance::Experimental),
        Choice::Source
    );
    assert_eq!(
        choose(&[safe], 0.1, false, Assurance::Experimental),
        Choice::Source
    );
    assert_eq!(
        choose(&[safe], f64::NAN, true, Assurance::Experimental),
        Choice::Source
    );
    assert_eq!(
        choose(&[], 1.0, true, Assurance::Experimental),
        Choice::Source
    );
    let malformed = Candidate {
        bound: f64::NAN,
        ..safe
    };
    assert_eq!(
        choose(&[malformed], 1.0, true, Assurance::Experimental),
        Choice::Source
    );
    let dense = Candidate {
        triangles: 10,
        ..safe
    };
    assert_eq!(
        choose(&[dense, safe], 0.1, true, Assurance::Experimental),
        Choice::Cut(1)
    );
}

#[test]
fn pose_dependent_cut_witness_probe() {
    let (model, skeleton) = mannequin();
    report_witness_poses(&model, &skeleton);
}

fn report_witness_poses(model: &ornis_gltf::Model, skeleton: &super::super::Skeleton) {
    let meshes: Vec<_> = model.primitives.iter().map(|p| &p.mesh).collect();
    let (fixtures, extent) = mannequin_fixtures(&meshes);
    for (name, palette) in sampled_poses(model, skeleton)
        .into_iter()
        .filter(|(name, _)| name == "rest" || name.ends_with("@0.37"))
    {
        let mut text = format!("pose={name} extent={extent:.6}");
        for (i, mesh) in meshes.iter().enumerate() {
            if !supported(mesh, &palette) {
                write!(text, " p{i}[fallback=unsupported]").unwrap();
                continue;
            }
            let posed = skin(mesh, &palette);
            write!(
                text,
                " p{i}[{}]",
                report_fixture(mesh, &palette, &posed, &fixtures[i], extent)
            )
            .unwrap();
        }
        writeln!(
            std::io::stderr(),
            "::notice title=Pose-aware witness probe::{text}"
        )
        .expect("write diagnostics");
    }
}

#[test]
fn rejected_surfaces_and_nonfinite_candidates_never_select_a_cut() {
    let vertices = [Vec3::ZERO, Vec3::X, Vec3::Y];
    assert!(Surface::try_new(&[], &vertices).is_none());
    assert!(Surface::try_new(&[[0, 1, 3]], &vertices).is_none());
    assert!(Surface::try_new(&[[0, 1, 2]], &[Vec3::NAN; 3]).is_none());
    assert!(Surface::try_new(&[[0, 1, 2]], &[Vec3::splat(1e9); 3]).is_none());
    let unbounded = Candidate {
        triangles: 1,
        bound: f64::INFINITY,
        uniform_level: true,
    };
    assert_eq!(
        choose(&[unbounded], 1.0, true, Assurance::Experimental),
        Choice::Source
    );
    assert_eq!(
        choose(&[unbounded], -1.0, true, Assurance::Experimental),
        Choice::Source
    );
}

#[test]
fn witness_bounds_dominate_sampled_asymmetric_surfaces() {
    let vertices = [
        Vec3::ZERO,
        Vec3::X * 3.0,
        Vec3::Y,
        Vec3::new(0.0, 0.0, 0.2),
        Vec3::new(1.0, 0.0, 0.5),
        Vec3::new(0.0, 1.0, 0.2),
        Vec3::new(2.0, 0.0, 0.2),
        Vec3::new(3.0, 0.0, 0.2),
        Vec3::new(2.0, 1.0, 0.2),
    ];
    let source = Surface::new(&[[0, 1, 2]], &vertices);
    let target = Surface::new(&[[3, 4, 5], [6, 7, 8]], &vertices);
    let (forward, reverse) = symmetric_bound(&source, &target).unwrap();
    assert!(forward > 0.0 && reverse > 0.0);
    assert!(f64::from(surface::measure(&source, &target).max) <= forward + 1e-5);
    assert!(f64::from(surface::measure(&target, &source).max) <= reverse + 1e-5);
}
