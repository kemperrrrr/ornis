//! Posed LOD errors in the identity pose on a volumetric mesh: the
//! posed errors re-measure the bind simplification, so they track
//! the bind errors and stay monotone — no cluster the bind records
//! can select turns unselectable posed.

use super::*;

/// A lat-long sphere soup: `sectors` around, half as many stacks,
/// poles duplicated per sector (the build welds them).
fn sphere() -> (Vec<[f32; 3]>, Vec<u32>) {
    let sectors: u32 = 1 << (2 + 2 + 1);
    let stacks = sectors / 2;
    let mut positions = Vec::new();
    for ring in 0..=stacks {
        let phi = std::f32::consts::PI * f32::from(ring) / f32::from(stacks);
        for sector in 0..sectors {
            let theta = std::f32::consts::TAU * f32::from(sector) / f32::from(sectors);
            positions.push([
                phi.sin() * theta.cos(),
                phi.cos(),
                phi.sin() * theta.sin(),
            ]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..stacks {
        for sector in 0..sectors {
            let next = (sector + 1) % sectors;
            let a = ring * sectors + sector;
            let b = ring * sectors + next;
            let c = (ring + 1) * sectors + sector;
            let d = (ring + 1) * sectors + next;
            indices.extend([a, b, c, b, d, c]);
        }
    }
    (positions, indices)
}

#[test]
fn posed_identity_errors_track_the_bind_errors() {
    let (positions, indices) = sphere();
    let dag = ClusterDag::build(&positions, &indices);
    let joints = vec![[0, 0, 0, 0]; positions.len()];
    let weights = vec![[1.0, 0.0, 0.0, 0.0]; positions.len()];
    let skin = DagSkin {
        joints: &joints,
        weights: &weights,
    };
    let identity: [JointMatrix; 1] = [[
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]];
    let posed = dag
        .posed_lods(&positions, &skin, &identity)
        .expect("the identity pose is valid");
    let bind = dag.lods();
    assert_eq!(posed.len(), bind.len());
    assert!(
        bind.iter().any(|lod| lod.parent.error.is_finite()),
        "the sphere DAG simplified some group"
    );
    assert!(
        bind.iter().any(|lod| lod.own.error > 0.0),
        "the sphere DAG simplified past the first level"
    );
    for (got, want) in posed.iter().zip(bind.iter()) {
        assert!(
            got.parent.error >= got.own.error,
            "posed parent error {} below own {}",
            got.parent.error,
            got.own.error
        );
        if want.own.error < want.parent.error {
            assert!(
                got.own.error < got.parent.error,
                "posed unselectable: own {} parent {} (bind {} {})",
                got.own.error,
                got.parent.error,
                want.own.error,
                want.parent.error
            );
        }
        if want.parent.error.is_finite() {
            assert!(
                got.parent.error <= want.parent.error * 2.0,
                "posed error {} over twice the bind {}",
                got.parent.error,
                want.parent.error
            );
            assert!(
                want.parent.error <= got.parent.error * 2.0,
                "bind error {} over twice the posed {}",
                want.parent.error,
                got.parent.error
            );
        }
    }
}
