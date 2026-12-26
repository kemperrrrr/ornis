//! Actual DAG-selected mixed cut on a single synthetic sphere primitive.
use super::super::{
    build_cut_for_view, junctions, replacement_audit,
    seams::{self, MeshView},
};
use super::{Assurance, Candidate, Choice, choose, edge_audit};
use glam::Vec3;
use ornis_assets::cluster_dag::{ClusterDag, DagAttributes, DagView};
use std::io::Write as _;

fn sphere() -> (Vec<[f32; 3]>, Vec<u32>) {
    const CELLS: u32 = 16;
    const FACES: [[[f32; 3]; 3]; 6] = [
        [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        [[-1., 0., 0.], [0., 0., 1.], [0., 1., 0.]],
        [[0., 1., 0.], [0., 0., 1.], [1., 0., 0.]],
        [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]],
        [[0., 0., 1.], [1., 0., 0.], [0., 1., 0.]],
        [[0., 0., -1.], [0., 1., 0.], [1., 0., 0.]],
    ];
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for [n, u, v] in FACES {
        let base = positions.len() as u32;
        for y in 0..=CELLS {
            for x in 0..=CELLS {
                let a = 2.0 * x as f32 / CELLS as f32 - 1.0;
                let b = 2.0 * y as f32 / CELLS as f32 - 1.0;
                let p: [f32; 3] = std::array::from_fn(|i| n[i] + a * u[i] + b * v[i]);
                let len = p.iter().map(|v| v * v).sum::<f32>().sqrt();
                positions.push(p.map(|v| v / len));
            }
        }
        for y in 0..CELLS {
            for x in 0..CELLS {
                let c = base + y * (CELLS + 1) + x;
                indices.extend([c, c + 1, c + CELLS + 2, c, c + CELLS + 2, c + CELLS + 1]);
            }
        }
    }
    (positions, indices)
}

#[test]
fn real_dag_mixed_cut_is_inspected_and_rejected() {
    let (raw, indices) = sphere();
    let (dag, history) = ClusterDag::build_with_provenance(
        &raw,
        &indices,
        &DagAttributes {
            normals: None,
            uvs: None,
            skin: None,
        },
    );
    let reduction_audit = replacement_audit::measure(&dag, &history, None);
    let source: Vec<_> = indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    let posed: Vec<_> = raw
        .iter()
        .map(|&p| {
            let p = Vec3::from_array(p);
            p + Vec3::Z * (0.2 * p.x * p.x)
        })
        .collect();
    let reference = MeshView {
        raw: &raw,
        posed: &posed,
        triangles: &source,
        owners: None,
    };
    let mut mixed = 0;
    for distance in [1.5_f32, 3., 6., 12., 24., 48., 96., 192.] {
        let view = DagView {
            eye: [0.48 * distance, 0.6 * distance, 0.64 * distance],
            pixels_per_unit: 800.0,
            threshold: 1.0,
        };
        let cut = build_cut_for_view(&dag, &view);
        if cut.levels.len() <= 1 {
            continue;
        }
        mixed += 1;
        let candidate = MeshView {
            triangles: &cut.triangles,
            owners: Some(&cut.owners),
            ..reference
        };
        let seam = seams::measure(&[candidate], &[reference]);
        let junction = junctions::measure(&[candidate]);
        let edge = edge_audit::check(&reference, &candidate);
        let used = history
            .frontier_reductions(&cut.clusters)
            .expect("real DAG cut is a frontier");
        let groups_ok = reduction_audit.all_used_pass(&used);
        writeln!(std::io::stderr(), "::notice title=Mixed DAG::distance={distance} levels={:?} tris={} source={} unmatched={} raw_delta={} cluster_gaps={} split_candidates={} split_gaps={} edge={edge:?} frontier=true groups_ok={groups_ok} used={} total_groups={} passed_groups={}", cut.levels, cut.triangles.len(), source.len(), seam.raw_unmatched, seam.raw_boundary_delta, seam.gapped_cluster, junction.cluster_candidates, junction.cluster_gaps, used.len(), reduction_audit.groups, reduction_audit.passed).expect("diagnostic");
        let unconfirmed = Candidate {
            triangles: cut.triangles.len(),
            bound: 0.0,
            uniform_level: cut.levels.len() == 1,
        };
        assert_eq!(
            choose(&[unconfirmed], 1.0, true, Assurance::Experimental),
            Choice::Source
        );
        assert_eq!(
            choose(&[unconfirmed], 1.0, true, Assurance::Certified),
            Choice::Source
        );
    }
    assert!(mixed > 0, "expected an actual mixed-level DAG selection");
}
