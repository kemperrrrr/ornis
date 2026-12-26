//! CPU research: sampled surface distances and posed edge gaps on static cuts.
mod junctions;
mod pose_selection;
mod replacement_audit;
mod seams;
mod surface;

use std::collections::BTreeSet;
use std::fmt::Write as FmtWrite;
use std::io::Write as IoWrite;
use std::path::PathBuf;

use glam::Vec3;
use ornis_app::anim_wiring::skeleton_from_loaded;
use ornis_assets::cluster_dag::{ClusterDag, DagAttributes, DagView};
use ornis_gltf::LoadedMesh;

use super::{Skeleton, sampled_poses, skin};
use seams::MeshView;
use surface::Surface;

struct Cut {
    triangles: Vec<[u32; 3]>,
    levels: BTreeSet<usize>,
    owners: Vec<usize>,
    clusters: Vec<u32>,
    frontier: bool,
    replacements_ok: bool,
    reductions_used: usize,
}

struct Fixture<'a> {
    mesh: &'a LoadedMesh,
    source: Vec<[u32; 3]>,
    cuts: Vec<Cut>,
    reduction_audit: replacement_audit::Audit,
    leaves_match: bool,
}

fn mannequin() -> (ornis_gltf::Model, Skeleton) {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/starter/ual1_standard.glb");
    let model = ornis_gltf::load_path(&path).expect("load mannequin");
    assert_eq!(model.primitives.len(), 2);
    assert_eq!(model.primitives[0].node, model.primitives[1].node);
    let node = &model.nodes[model.primitives[0].node.index()];
    let skeleton = skeleton_from_loaded(&model.skins[node.skin.expect("skin")]);
    (model, skeleton)
}

fn mannequin_fixtures<'a>(meshes: &[&'a LoadedMesh]) -> (Vec<Fixture<'a>>, f32) {
    let (center, extent) = view_origin(meshes);
    let fixtures = meshes
        .iter()
        .map(|mesh| fixture(mesh, center, extent))
        .collect();
    (fixtures, extent)
}

fn source_triangles(mesh: &LoadedMesh) -> Vec<[u32; 3]> {
    assert_eq!(mesh.indices.len() % 3, 0);
    mesh.indices
        .chunks_exact(3)
        .filter_map(|t| {
            (t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).then_some([t[0], t[1], t[2]])
        })
        .collect()
}

fn view_origin(meshes: &[&LoadedMesh]) -> (Vec3, f32) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for point in meshes.iter().flat_map(|mesh| &mesh.positions) {
        let point = Vec3::from_array(*point);
        min = min.min(point);
        max = max.max(point);
    }
    let extent = (max - min).max_element();
    assert!(extent.is_finite() && extent > 0.0);
    ((min + max) * 0.5, extent)
}

fn build_cut(dag: &ClusterDag, eye: Vec3) -> Cut {
    let view = DagView {
        eye: eye.to_array(),
        pixels_per_unit: 1303.7,
        threshold: 1.0,
    };
    build_cut_for_view(dag, &view)
}

fn build_cut_for_view(dag: &ClusterDag, view: &DagView) -> Cut {
    let selected = dag.select(view);
    assert!(!selected.is_empty());
    assert_eq!(selected, dag.walk(view).clusters);
    let clusters = dag.clusters();
    let mut levels = BTreeSet::new();
    let mut triangles = Vec::new();
    let mut owners = Vec::new();
    for &index in &selected {
        let level = clusters
            .levels
            .iter()
            .position(|range| range.contains(&index))
            .expect("cluster level");
        levels.insert(level);
        let corners: Vec<_> = clusters
            .corners(&clusters.meshlets[index as usize])
            .collect();
        owners.extend(std::iter::repeat_n(index as usize, corners.len()));
        triangles.extend(corners);
    }
    assert!(!triangles.is_empty());
    Cut {
        triangles,
        levels,
        owners,
        clusters: selected,
        frontier: false,
        replacements_ok: false,
        reductions_used: 0,
    }
}

fn fixture<'a>(mesh: &'a LoadedMesh, center: Vec3, extent: f32) -> Fixture<'a> {
    fixture_with_builder(mesh, center, extent, false)
}

fn fixture_with_builder<'a>(
    mesh: &'a LoadedMesh,
    center: Vec3,
    extent: f32,
    indexed: bool,
) -> Fixture<'a> {
    assert!(mesh.morph_targets.is_empty());
    let build = if indexed {
        ClusterDag::build_with_indexed_boundaries
    } else {
        ClusterDag::build_with_provenance
    };
    let (dag, history) = build(
        &mesh.positions,
        &mesh.indices,
        &DagAttributes {
            normals: mesh.normals.as_deref(),
            uvs: mesh.uvs.as_deref(),
            skin: None,
        },
    );
    let reduction_audit = replacement_audit::measure(&dag, &history, Some(mesh));
    let leaves_match = replacement_audit::source_leaves_match(&dag, &history, &mesh.indices);
    let cuts = [1.5_f32, 8.0, 100.0]
        .map(|distance| {
            let mut cut = build_cut(&dag, center + Vec3::Z * (extent * distance));
            if let Some(groups) = history.frontier_reductions(&cut.clusters) {
                cut.frontier = true;
                cut.reductions_used = groups.len();
                cut.replacements_ok = reduction_audit.all_used_pass(&groups);
            }
            cut
        })
        .into();
    Fixture {
        mesh,
        source: source_triangles(mesh),
        cuts,
        reduction_audit,
        leaves_match,
    }
}

fn views<'a>(
    fixtures: &'a [Fixture<'a>],
    skinned: &'a [Vec<Vec3>],
    cuts: Option<[usize; 2]>,
) -> Vec<MeshView<'a>> {
    fixtures
        .iter()
        .enumerate()
        .map(|(i, fixture)| MeshView {
            raw: &fixture.mesh.positions,
            posed: &skinned[i],
            owners: cuts.map(|indices| fixture.cuts[indices[i]].owners.as_slice()),
            triangles: cuts.map_or(&fixture.source, |indices| {
                &fixture.cuts[indices[i]].triangles
            }),
        })
        .collect()
}

fn report_pose(fixtures: &[Fixture<'_>], name: &str, skinned: &[Vec<Vec3>]) {
    let sources = views(fixtures, skinned, None);
    let source_surfaces: Vec<_> = sources
        .iter()
        .map(|view| Surface::new(view.triangles, view.posed))
        .collect();
    let surfaces: Vec<Vec<_>> = fixtures
        .iter()
        .enumerate()
        .map(|(i, f)| {
            f.cuts
                .iter()
                .map(|cut| Surface::new(&cut.triangles, &skinned[i]))
                .collect()
        })
        .collect();
    for source in &source_surfaces {
        let same = surface::measure(source, source);
        assert!(same.count > 0);
        assert!(same.max < 1e-4, "self surface comparison");
    }
    let baseline = seams::measure(&sources, &sources);
    let source_junction = junctions::measure(&sources);
    assert_eq!(baseline.raw_boundary_delta, 0);
    let scenes = [
        ("near", [0, 0]),
        ("middle", [1, 1]),
        ("far", [2, 2]),
        ("mixed_material", [0, 2]),
    ];
    let mut report = format!(
        "pose={name} baseline[raw_unmatched={},internal_gaps={},material_gaps={},max_internal={:.6},max_material={:.6}, material_junctions={},junction_gaps={},junction_max={:.6}]",
        baseline.raw_unmatched,
        baseline.gapped_internal,
        baseline.gapped_material,
        baseline.max_internal,
        baseline.max_material,
        source_junction.material_candidates,
        source_junction.material_gaps,
        source_junction.max_material
    );
    let probe = SceneProbe {
        fixtures,
        skinned,
        sources: &source_surfaces,
        surfaces: &surfaces,
        source_views: &sources,
    };
    for (label, cuts) in scenes {
        probe.report(&mut report, label, cuts);
    }
    writeln!(
        std::io::stderr(),
        "::notice title=Animated DAG quality::{report}"
    )
    .expect("write diagnostics");
}

struct SceneProbe<'a> {
    fixtures: &'a [Fixture<'a>],
    skinned: &'a [Vec<Vec3>],
    sources: &'a [Surface],
    surfaces: &'a [Vec<Surface>],
    source_views: &'a [MeshView<'a>],
}

impl SceneProbe<'_> {
    fn report(&self, report: &mut String, label: &str, cuts: [usize; 2]) {
        let mut details = String::new();
        for (primitive, &cut_index) in cuts.iter().enumerate() {
            let cut = &self.surfaces[primitive][cut_index];
            let forward = surface::measure(&self.sources[primitive], cut);
            let reverse = surface::measure(cut, &self.sources[primitive]);
            write!(details, " p{primitive}(tri={},levels={:?},n={}/{},src_cut_mean_max={:.6}/{:.6},cut_src_mean_max={:.6}/{:.6})", self.fixtures[primitive].cuts[cut_index].triangles.len(), self.fixtures[primitive].cuts[cut_index].levels, forward.count, reverse.count, forward.mean, forward.max, reverse.mean, reverse.max).unwrap();
        }
        let candidate = views(self.fixtures, self.skinned, Some(cuts));
        let seam = seams::measure(&candidate, self.source_views);
        let junction = junctions::measure(&candidate);
        write!(report, " {label}[{details} raw_delta={}/{} unmatched={} pairs={}/{}, gaps={}/{}, max_gaps={:.6}/{:.6}, cluster_pairs={}, cluster_gaps={}, cluster_max={:.6}, junction_candidates={}/{}, junction_gaps={}/{}, junction_max={:.6}/{:.6}]", seam.raw_boundary_delta, seam.per_material_boundary_delta, seam.raw_unmatched, seam.paired_internal, seam.paired_material, seam.gapped_internal, seam.gapped_material, seam.max_internal, seam.max_material, seam.paired_cluster, seam.gapped_cluster, seam.max_cluster, junction.cluster_candidates, junction.material_candidates, junction.cluster_gaps, junction.material_gaps, junction.max_cluster, junction.max_material).unwrap();
    }
}

#[test]
fn sampled_deformation_and_edge_gaps_for_static_dag_cuts() {
    let (model, skeleton) = mannequin();
    let meshes: Vec<_> = model.primitives.iter().map(|p| &p.mesh).collect();
    let (fixtures, _extent) = mannequin_fixtures(&meshes);
    assert!(
        fixtures.iter().any(|f| f
            .cuts
            .iter()
            .any(|c| c.levels.iter().any(|&level| level > 0))),
        "exercise a simplified cut"
    );
    for (name, palette) in sampled_poses(&model, &skeleton)
        .into_iter()
        .filter(|(name, _)| name == "rest" || name.ends_with("@0.37"))
    {
        let skinned: Vec<_> = meshes.iter().map(|mesh| skin(mesh, &palette)).collect();
        report_pose(&fixtures, &name, &skinned);
    }
}
