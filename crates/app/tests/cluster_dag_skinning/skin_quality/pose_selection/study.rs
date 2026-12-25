//! Slow, explicitly invoked multi-model research probe; not a runtime path.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use glam::Vec3;
use ornis_animation::{JointTrs, SkelClip};
use ornis_app::anim_wiring::{skel_clip_from_loaded, skeleton_from_loaded};

use super::super::super::{
    Skeleton, canonical_staged_weights, palette, palette_from_locals, sample_locals, skin,
};
use super::super::{Fixture, fixture_with_builder, junctions, seams, surface, view_origin};
use super::{
    Assurance, Candidate, Choice, Surface, choose, edge_audit, oracle64, outward, supported,
    symmetric_bound,
};

const BUDGETS: [f64; 4] = [0.005, 0.01, 0.02, 0.05];
const FRACTIONS: [f32; 4] = [0.0, 0.25, 0.5, 0.75];

fn scene_views<'a>(
    fixtures: &'a [Fixture<'a>],
    posed: &'a [Vec<Vec3>],
    choices: &[Choice],
) -> Vec<seams::MeshView<'a>> {
    assert_eq!(fixtures.len(), posed.len());
    assert_eq!(fixtures.len(), choices.len());
    fixtures
        .iter()
        .zip(posed)
        .zip(choices)
        .map(|((f, p), choice)| {
            let cut = match choice {
                Choice::Source => None,
                Choice::Cut(index) => Some(&f.cuts[*index]),
            };
            seams::MeshView {
                raw: &f.mesh.positions,
                posed: p,
                triangles: cut.map_or(&f.source, |c| &c.triangles),
                owners: cut.map(|c| c.owners.as_slice()),
            }
        })
        .collect()
}

fn note(label: &str, text: &str) {
    writeln!(std::io::stderr(), "::notice title={label}::{text}").expect("diagnostic output");
}

fn seam_report(fixtures: &[Fixture<'_>], posed: &[Vec<Vec3>], choices: &[Choice]) -> String {
    let source = scene_views(fixtures, posed, &vec![Choice::Source; fixtures.len()]);
    let selected = scene_views(fixtures, posed, choices);
    let base = seams::measure(&source, &source);
    let seam = seams::measure(&selected, &source);
    let original_junction = junctions::measure(&source);
    let junction = junctions::measure(&selected);
    format!(
        "source_unmatched={} unmatched={} raw_delta={} material_delta={} cluster_pairs={} cluster_gaps={} material_pairs={} material_gaps={} source_junction={}/{} junction={}/{}, gaps={}/{} max={:.6}/{:.6}",
        base.raw_unmatched,
        seam.raw_unmatched,
        seam.raw_boundary_delta,
        seam.per_material_boundary_delta,
        seam.paired_cluster,
        seam.gapped_cluster,
        seam.paired_material,
        seam.gapped_material,
        original_junction.cluster_candidates,
        original_junction.material_candidates,
        junction.cluster_candidates,
        junction.material_candidates,
        junction.cluster_gaps,
        junction.material_gaps,
        junction.max_cluster,
        junction.max_material
    )
}

fn same_indexed_triangles(a: &[[u32; 3]], b: &[[u32; 3]]) -> bool {
    let sorted = |triangles: &[[u32; 3]]| {
        let mut triangles = triangles.to_vec();
        for triangle in &mut triangles {
            triangle.sort_unstable();
        }
        triangles.sort_unstable();
        triangles
    };
    sorted(a) == sorted(b)
}

/// Independent f64 plane residual for each sampled triangle centroid.
/// A centroid is inside its triangle in exact arithmetic. This measures
/// roundoff in the local check, not distance to arbitrary other surfaces.
fn centroid_plane_residual(triangles: &[[u32; 3]], posed: &[Vec3]) -> (f64, usize) {
    let count = triangles.len().min(128);
    let mut maximum = 0.0_f64;
    let mut degenerate = 0;
    for i in 0..count {
        let [a, b, c] =
            triangles[i * triangles.len() / count].map(|j| posed[j as usize].as_dvec3());
        let normal = (b - a).cross(c - a);
        let length = normal.length();
        if length == 0.0 || !length.is_finite() {
            degenerate += 1;
            continue;
        }
        let centroid = (a + b + c) / 3.0;
        maximum = maximum.max((centroid - a).dot(normal).abs() / length);
    }
    (maximum, degenerate)
}

#[derive(Default)]
struct Timings {
    build: Duration,
    witness: Duration,
    sample: Duration,
    oracle: Duration,
    outward: Duration,
    cheap: Duration,
    edge: Duration,
}

fn assess(
    f: &Fixture<'_>,
    posed: &[Vec3],
    extent: f32,
    timing: &mut Timings,
) -> (Vec<Candidate>, Vec<Candidate>, Vec<Candidate>, String) {
    let start = Instant::now();
    let source = Surface::try_new(&f.source, posed);
    timing.build += start.elapsed();
    let Some(source) = source else {
        return (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            "invalid_source".to_owned(),
        );
    };
    let mut candidates = Vec::new();
    let mut edge_only = Vec::new();
    let mut lineage_only = Vec::new();
    let source_view = seams::MeshView {
        raw: &f.mesh.positions,
        posed,
        triangles: &f.source,
        owners: None,
    };
    let start = Instant::now();
    let self_sample = surface::measure(&source, &source).max;
    let (plane_residual, degenerate) = centroid_plane_residual(&f.source, posed);
    timing.sample += start.elapsed();
    let start = Instant::now();
    let self_oracle =
        oracle64::measure(source.triangles(), source.triangles()).expect("finite self oracle");
    timing.oracle += start.elapsed();
    let source_audit = edge_audit::check(&source_view, &source_view);
    let mut details = format!(
        " source_tri={} source_audit={source_audit:?} self_sample={self_sample:.6} self_oracle64={:.9} oracle_samples={} centroid_plane64={plane_residual:.3e} degenerate={degenerate}",
        f.source.len(),
        self_oracle.max,
        self_oracle.count
    );
    for (index, cut) in f.cuts.iter().enumerate() {
        let candidate = Candidate {
            triangles: cut.triangles.len(),
            bound: f64::INFINITY,
            uniform_level: cut.levels.len() == 1,
        };
        let start = Instant::now();
        let target = Surface::try_new(&cut.triangles, posed);
        timing.build += start.elapsed();
        let Some(target) = target else {
            candidates.push(candidate);
            edge_only.push(candidate);
            lineage_only.push(candidate);
            write!(details, " cut{index}=invalid").unwrap();
            continue;
        };
        let start = Instant::now();
        let cut_view = seams::MeshView {
            triangles: &cut.triangles,
            owners: Some(&cut.owners),
            ..source_view
        };
        let edge_result = edge_audit::check(&source_view, &cut_view);
        timing.edge += start.elapsed();
        let start = Instant::now();
        let (a, b) = symmetric_bound(&source, &target).unwrap_or((f64::INFINITY, f64::INFINITY));
        timing.witness += start.elapsed();
        let start = Instant::now();
        let conservative_a = outward::directed(&source, &target).unwrap_or(f64::INFINITY);
        let conservative_b = outward::directed(&target, &source).unwrap_or(f64::INFINITY);
        timing.outward += start.elapsed();
        let start = Instant::now();
        let cheap_a = outward::cheap(&source, &target).unwrap_or(f64::INFINITY);
        let cheap_b = outward::cheap(&target, &source).unwrap_or(f64::INFINITY);
        timing.cheap += start.elapsed();
        let start = Instant::now();
        let sampled_a = surface::measure(&source, &target).max;
        let sampled_b = surface::measure(&target, &source).max;
        timing.sample += start.elapsed();
        let start = Instant::now();
        let reference_a =
            oracle64::measure(source.triangles(), target.triangles()).expect("finite oracle");
        let reference_b =
            oracle64::measure(target.triangles(), source.triangles()).expect("finite oracle");
        timing.oracle += start.elapsed();
        // This is an empirical check, not a floating-point certificate.
        let tolerance = f64::from(extent.max(1.0)) * 1e-4;
        assert!(f64::from(sampled_a) <= a + tolerance);
        assert!(f64::from(sampled_b) <= b + tolerance);
        assert!(
            reference_a.max <= conservative_a + tolerance
                && reference_b.max <= conservative_b + tolerance
        );
        assert!(reference_a.max <= cheap_a + tolerance && reference_b.max <= cheap_b + tolerance);
        candidates.push(Candidate {
            bound: conservative_a.max(conservative_b),
            ..candidate
        });
        edge_only.push(Candidate {
            bound: conservative_a.max(conservative_b),
            uniform_level: edge_result.is_ok(),
            ..candidate
        });
        lineage_only.push(Candidate {
            bound: conservative_a.max(conservative_b),
            uniform_level: f.leaves_match
                && cut.frontier
                && cut.replacements_ok
                && edge_result.is_ok(),
            ..candidate
        });
        write!(
            details,
            " c{index}={}/{a:.6}/{b:.6}/{sampled_a:.6}/{sampled_b:.6}/oracle64:{:.9}/{:.9}/outward:{conservative_a:.9}/{conservative_b:.9}/cheap:{cheap_a:.9}/{cheap_b:.9}/levels:{:?}/edge:{edge_result:?}/frontier:{}/groups:{}/used:{}/sameidx:{}",
            cut.triangles.len(),
            reference_a.max, reference_b.max, cut.levels, cut.frontier, cut.replacements_ok, cut.reductions_used,
            same_indexed_triangles(&f.source, &cut.triangles)
        )
        .unwrap();
    }
    (candidates, edge_only, lineage_only, details)
}

// Compares the f32 CPU result with an f64 evaluation using the same rounded
// canonical weights and palette; diagnostic only, not an error certificate.
fn skin_residual(mesh: &ornis_gltf::LoadedMesh, palette: &[glam::Mat4], posed: &[Vec3]) -> f64 {
    let matrices: Vec<_> = palette
        .iter()
        .map(|m| glam::DMat4::from_cols_array(&m.to_cols_array().map(f64::from)))
        .collect();
    let joints = mesh.joints.as_ref().unwrap();
    let weights = mesh.weights.as_ref().unwrap();
    let mut maximum = 0.0_f64;
    for (i, position) in mesh.positions.iter().enumerate() {
        let p = Vec3::from_array(*position).as_dvec3();
        let weights = canonical_staged_weights(weights[i]);
        let mut reference = glam::DVec3::ZERO;
        for (slot, weight) in weights.into_iter().enumerate() {
            let matrix = matrices
                .get(joints[i][slot] as usize)
                .copied()
                .unwrap_or(glam::DMat4::IDENTITY);
            reference += matrix.transform_point3(p) * f64::from(weight);
        }
        maximum = maximum.max(reference.distance(posed[i].as_dvec3()));
    }
    maximum
}

fn evaluate_pose(label: &str, fixtures: &[Fixture<'_>], extent: f32, palette: &[glam::Mat4]) {
    if fixtures.iter().any(|f| !supported(f.mesh, palette)) {
        note(
            "Expanded pose selection",
            &format!("{label} fallback=unsupported"),
        );
        return;
    }
    let start = Instant::now();
    let posed: Vec<_> = fixtures.iter().map(|f| skin(f.mesh, palette)).collect();
    let skin_time = start.elapsed();
    let skin64 = fixtures
        .iter()
        .zip(&posed)
        .map(|(f, p)| skin_residual(f.mesh, palette, p))
        .fold(0.0_f64, f64::max);
    let mut timing = Timings::default();
    let results: Vec<_> = fixtures
        .iter()
        .zip(&posed)
        .map(|(f, p)| assess(f, p, extent, &mut timing))
        .collect();
    let mut choices = Vec::new();
    for (index, (candidates, hypothetical, lineage, detail)) in results.iter().enumerate() {
        let mut budgets = String::new();
        for fraction in BUDGETS {
            let choice = choose(
                candidates,
                f64::from(extent) * fraction,
                true,
                Assurance::Experimental,
            );
            assert_eq!(
                choose(
                    candidates,
                    f64::from(extent) * fraction,
                    true,
                    Assurance::Certified
                ),
                Choice::Source
            );
            let provisional = choose(
                hypothetical,
                f64::from(extent) * fraction,
                true,
                Assurance::Experimental,
            );
            let traced = choose(
                lineage,
                f64::from(extent) * fraction,
                true,
                Assurance::Experimental,
            );
            write!(
                budgets,
                " {fraction:.3}={choice:?}/edge_only:{provisional:?}/trace_only:{traced:?}"
            )
            .unwrap();
            if fraction == 0.01 {
                choices.push(choice);
            }
        }
        note(
            "Expanded pose selection",
            &format!("{label} p{index} extent={extent:.6}{detail}{budgets}"),
        );
    }
    let start = Instant::now();
    let seams = seam_report(fixtures, &posed, &choices);
    let seam_time = start.elapsed();
    note(
        "Expanded pose seams and timing",
        &format!(
            "{label} selected={choices:?} skin_ms={:.3} skin64={skin64:.9} bvh_ms={:.3} witness_ms={:.3} outward_ms={:.3} cheap_ms={:.3} edge_ms={:.3} sample_ms={:.3} oracle_ms={:.3} seam_ms={:.3} {seams}",
            skin_time.as_secs_f64() * 1000.0,
            timing.build.as_secs_f64() * 1000.0,
            timing.witness.as_secs_f64() * 1000.0,
            timing.outward.as_secs_f64() * 1000.0,
            timing.cheap.as_secs_f64() * 1000.0,
            timing.edge.as_secs_f64() * 1000.0,
            timing.sample.as_secs_f64() * 1000.0,
            timing.oracle.as_secs_f64() * 1000.0,
            seam_time.as_secs_f64() * 1000.0
        ),
    );
    let far = vec![Choice::Cut(2); fixtures.len()];
    note(
        "Expanded pose forced far",
        &format!("{label} {}", seam_report(fixtures, &posed, &far)),
    );
    if fixtures.len() == 2 {
        let mixed = [Choice::Cut(0), Choice::Cut(2)];
        note(
            "Expanded pose forced mixed cuts",
            &format!("{label} {}", seam_report(fixtures, &posed, &mixed)),
        );
    }
}

fn blended_palette(
    skeleton: &Skeleton,
    a: &SkelClip,
    b: &SkelClip,
    weight: f32,
) -> Vec<glam::Mat4> {
    let a = sample_locals(skeleton, Some((a, a.duration * 0.25)));
    let b = sample_locals(skeleton, Some((b, b.duration * 0.25)));
    let locals: Vec<_> = a
        .iter()
        .zip(&b)
        .map(|(a, b)| JointTrs {
            translation: a.translation.lerp(b.translation, weight),
            rotation: a.rotation.slerp(b.rotation, weight),
            scale: a.scale.lerp(b.scale, weight),
        })
        .collect();
    palette_from_locals(skeleton, &locals)
}

fn run_model(label: &str, model: &ornis_gltf::Model, clip_names: &[&str], indexed: bool) {
    assert!(!model.primitives.is_empty());
    let first = &model.primitives[0];
    let node = &model.nodes[first.node.index()];
    let skin_index = node.skin.expect("fixture skin");
    assert!(
        model
            .primitives
            .iter()
            .all(|p| model.nodes[p.node.index()].skin == Some(skin_index))
    );
    let skeleton: Skeleton = skeleton_from_loaded(&model.skins[skin_index]);
    let meshes: Vec<_> = model.primitives.iter().map(|p| &p.mesh).collect();
    let (center, extent) = view_origin(&meshes);
    let build = Instant::now();
    let fixtures: Vec<_> = meshes
        .iter()
        .map(|m| fixture_with_builder(m, center, extent, indexed))
        .collect();
    for (primitive, fixture) in fixtures.iter().enumerate() {
        let report = &fixture.reduction_audit;
        note(
            "Provenance fixture",
            &format!(
                "model={label} p{primitive} indexed={indexed} leaves_match={} groups={} exact_boundaries={} first_failure={:?} before_invalid={} after_invalid={} changed={} changed_same_position={} changed_same_skin={}",
                fixture.leaves_match,
                report.groups,
                report.passed,
                report.first_failure,
                report.before_invalid,
                report.after_invalid,
                report.changed,
                report.changed_same_position,
                report.changed_same_skin
            ),
        );
    }
    note(
        "Expanded pose fixture",
        &format!(
            "model={label} primitives={} clips={} build_ms={:.3}",
            fixtures.len(),
            model.skel_clips.len(),
            build.elapsed().as_secs_f64() * 1000.0
        ),
    );
    evaluate_pose(
        &format!("model={label} pose=rest"),
        &fixtures,
        extent,
        &palette(&skeleton, None),
    );
    for name in clip_names {
        let source = model
            .skel_clips
            .iter()
            .find(|clip| clip.name == *name)
            .expect("research clip");
        let clip = skel_clip_from_loaded(source, &HashMap::new());
        for fraction in FRACTIONS {
            let pose = palette(&skeleton, Some((&clip, clip.duration * fraction)));
            evaluate_pose(
                &format!("model={label} pose={}@{fraction:.2}", source.name),
                &fixtures,
                extent,
                &pose,
            );
        }
    }
    if clip_names.len() < 2 {
        return;
    }
    let clips: Vec<_> = clip_names[..2]
        .iter()
        .map(|name| {
            let source = model
                .skel_clips
                .iter()
                .find(|clip| clip.name == *name)
                .expect("transition clip");
            skel_clip_from_loaded(source, &HashMap::new())
        })
        .collect();
    for weight in [0.25, 0.5, 0.75] {
        let pose = blended_palette(&skeleton, &clips[0], &clips[1], weight);
        evaluate_pose(
            &format!(
                "model={label} transition={}->{}@{weight:.2}",
                clip_names[0], clip_names[1]
            ),
            &fixtures,
            extent,
            &pose,
        );
    }
}

#[test]
fn triangle_identity_check_preserves_multiplicity() {
    let a = [[0, 1, 2], [2, 3, 0]];
    assert!(same_indexed_triangles(&a, &[[3, 0, 2], [2, 1, 0]]));
    assert!(!same_indexed_triangles(&a, &[[0, 1, 2], [0, 1, 2]]));
    assert!(!same_indexed_triangles(&a, &[[0, 1, 2]]));
}

#[test]
fn centroid_plane_probe_handles_flat_and_degenerate_faces() {
    let points = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let (residual, degenerates) = centroid_plane_residual(&[[0, 1, 2], [0, 0, 0]], &points);
    assert_eq!(degenerates, 1);
    assert_eq!(residual, 0.0);
}

#[test]
#[ignore = "slow CPU research probe; run explicitly in release mode"]
fn expanded_pose_study() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixtures: [(&str, PathBuf, &[&str]); 3] = [
        (
            "mannequin",
            root.join("../../assets/starter/ual1_standard.glb"),
            &["Idle_Loop", "Dance_Loop", "Sprint_Loop"],
        ),
        (
            "fox",
            root.join("tests/fixtures/fox/Fox.glb"),
            &["Survey", "Walk", "Run"],
        ),
        (
            "rigged-figure",
            root.join("tests/fixtures/rigged-figure/RiggedFigure.glb"),
            &["clip_0"],
        ),
    ];
    let indexed = std::env::var_os("ORNIS_INDEXED_EXPERIMENT").is_some();
    for (label, path, clips) in fixtures {
        let model = ornis_gltf::load_path(&path).expect("load research fixture");
        run_model(label, &model, clips, indexed);
    }
}
