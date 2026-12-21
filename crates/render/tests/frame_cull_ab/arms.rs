//! The interleaved arms of the frame A/B and their block order.

use ornis_render::meshlet_cull::DagWalkMode;
use ornis_render::{FrameCulling, LodSelection, ShadowLod};

/// One interleaved block kind: a culling mode, whether the instance
/// upload writes the whole frame as before the dirty runs (`off_full`,
/// the in-run reference of the upload), and whether the camera draw goes
/// through the GPU compaction and `draw_indexed_indirect` (`indirect`),
/// there split by the two-phase Hi-Z test (`occlusion`) or cut into the
/// meshlets inside the frustum and facing the eye (`meshlet`, #235), and
/// whether the camera list is split by mesh level (`lod`, [`BENCH_LOD`])
/// and which level the caster lists draw (`shadow_lod`, #373), and
/// whether the meshlet culling drops the meshlets that cover no pixel
/// centre (`pixel`, on but in `meshlet_nopx`), and whether the kept
/// meshlets are culled triangle by triangle and drawn as one index stream
/// (`stream`, the scene's room, #235), and whether the meshlets are the
/// clusters of the scene's cluster DAG instead of the sphere's levels
/// (`dag`, #385; only on a scene with a DAG, see [`runs`]), and whether
/// their culling tests every pair instead of walking the DAG's hierarchy
/// (`flat`, the walk's in-run reference).
#[derive(Clone, Copy)]
pub(super) struct Arm {
    pub(super) name: &'static str,
    pub(super) mode: FrameCulling,
    pub(super) full_upload: bool,
    pub(super) indirect: bool,
    pub(super) occlusion: bool,
    pub(super) meshlet: bool,
    pub(super) lod: bool,
    pub(super) shadow_lod: ShadowLod,
    pub(super) pixel: bool,
    pub(super) stream: bool,
    pub(super) dag: bool,
    pub(super) flat: bool,
}

impl Arm {
    /// The DAG walk the arm's block sets: the pair test when `flat`, else
    /// the walk — never the automatic choice, which would run a scene's
    /// walking and `_flat` arms alike.
    pub(super) const fn walk_mode(&self) -> DagWalkMode {
        if self.flat {
            DagWalkMode::Flat
        } else {
            DagWalkMode::Walk
        }
    }
}

/// LOD boundaries of the `lod` arm (#126): the scenes' spheres of radius
/// 0.5 under the 60° camera switch level about 29, 72, and 173 m from
/// the eye, so the `vertex` view draws all four levels.
pub(super) const BENCH_LOD: LodSelection = LodSelection {
    screen_sizes: [0.03, 0.012, 0.005],
    hysteresis: 0.1,
};

const fn arm(name: &'static str, mode: FrameCulling, full_upload: bool) -> Arm {
    Arm {
        name,
        mode,
        full_upload,
        indirect: false,
        occlusion: false,
        meshlet: false,
        lod: false,
        shadow_lod: ShadowLod::Camera,
        pixel: true,
        stream: false,
        dag: false,
        flat: false,
    }
}

/// [`MESHLET_DAG`] testing every pair of a listed instance and a cluster
/// instead of walking the DAG's hierarchy: the culling before #385 step
/// 5c, the walk's in-run reference. Reported next to [`MESHLET_DAG`].
const MESHLET_DAG_FLAT: Arm = Arm {
    name: "meshlet_dag_flat",
    flat: true,
    ..MESHLET_DAG
};

/// [`MESHLET_DAG_STREAM`] testing every pair (see [`MESHLET_DAG_FLAT`]).
const MESHLET_DAG_STREAM_FLAT: Arm = Arm {
    name: "meshlet_dag_stream_flat",
    flat: true,
    ..MESHLET_DAG_STREAM
};

/// [`MESHLET_DAG_HIZ`] testing every pair (see [`MESHLET_DAG_FLAT`]).
const MESHLET_DAG_HIZ_FLAT: Arm = Arm {
    name: "meshlet_dag_hiz_flat",
    flat: true,
    ..MESHLET_DAG_HIZ
};

/// The `bvh` arm; the `bvh_audit` block runs it past the first audit.
pub(super) const BVH: Arm = arm("bvh", FrameCulling::Bvh, false);

/// The default mode with indirect submission on (#233): the camera draw
/// is compacted on the GPU (the production `RenderSubmit` staging and the
/// `RenderPresent` dispatch, see `profile_prepare_indirect`), the shadow
/// views keep their CPU lists. Reported next to `auto`, not gated.
const INDIRECT: Arm = Arm {
    name: "indirect",
    mode: FrameCulling::Auto,
    full_upload: false,
    indirect: true,
    occlusion: false,
    meshlet: false,
    lod: false,
    shadow_lod: ShadowLod::Camera,
    pixel: true,
    stream: false,
    dag: false,
    flat: false,
};

/// [`INDIRECT`] with the g-buffer drawing the meshlets of the compacted
/// batch that pass the frustum and cone tests (#235, stage 2b): the
/// compute cull over (instance, meshlet) pairs into per-meshlet instance
/// lists and one indexed indirect draw per meshlet. Reported next to
/// `indirect` with the kept pairs of its last readback, not gated.
const MESHLET: Arm = Arm {
    name: "meshlet",
    meshlet: true,
    ..INDIRECT
};

/// [`MESHLET`] with the triangle stream (#235): the kept meshlets'
/// triangles tested one by one (frustum, back face, pixel centres) and the
/// survivors drawn by one `draw_indexed_indirect` through the
/// vertex-pulling entry, the pairs past the scene's room through the
/// lists. Reported next to `meshlet` with its stream's pairs and
/// triangles, not gated.
const MESHLET_STREAM: Arm = Arm {
    name: "meshlet_stream",
    stream: true,
    ..MESHLET
};

/// [`MESHLET`] without the pixel test (#235): the meshlets that cover no
/// pixel centre drawn too, the in-run reference of the test. Reported
/// next to `meshlet` with its kept pairs, not gated.
const MESHLET_NOPX: Arm = Arm {
    name: "meshlet_nopx",
    pixel: false,
    ..MESHLET
};

/// [`INDIRECT`] with the camera list split by mesh level ([`BENCH_LOD`]):
/// the GPU compaction's levels, the in-run reference of [`MESHLET_LOD`].
/// Reported, not gated.
const INDIRECT_LOD: Arm = Arm {
    name: "indirect_lod",
    lod: true,
    ..INDIRECT
};

/// [`MESHLET`] over the levels of [`INDIRECT_LOD`] (#235 review): the
/// meshlets of each instance's level, so the far spheres cull the few wide
/// meshlets of a coarse level. Reported next to `indirect_lod`, not gated.
const MESHLET_LOD: Arm = Arm {
    name: "meshlet_lod",
    lod: true,
    ..MESHLET
};

/// [`MESHLET_LOD`] with the triangle stream: the level-0 meshlets' kept
/// triangles as one stream, the coarse levels drawn whole. Reported next
/// to `meshlet_lod`, not gated. The `_hiz` arms have no stream arm: the
/// frames of the two Hi-Z phases draw the meshlets' lists.
const MESHLET_LOD_STREAM: Arm = Arm {
    name: "meshlet_lod_stream",
    stream: true,
    ..MESHLET_LOD
};

/// [`INDIRECT`] plus the two-phase Hi-Z occlusion test (#233 M1): the
/// compacted camera list split against the previous and the current
/// depth pyramid. Reported next to `indirect`, not gated.
const OCCLUSION: Arm = Arm {
    name: "occlusion",
    occlusion: true,
    ..INDIRECT
};

/// [`MESHLET`] plus the Hi-Z occlusion culling (#235): the meshlets take
/// its two phases over, each meshlet's sphere tested against the previous
/// and the current depth pyramid. Reported next to `occlusion`, not gated.
const MESHLET_HIZ: Arm = Arm {
    name: "meshlet_hiz",
    occlusion: true,
    ..MESHLET
};

/// [`MESHLET_LOD`] plus the Hi-Z occlusion culling: the two phases over
/// the level-0 meshlets, the coarse levels drawn whole. Reported next to
/// `meshlet_lod`, not gated.
const MESHLET_LOD_HIZ: Arm = Arm {
    name: "meshlet_lod_hiz",
    occlusion: true,
    ..MESHLET_LOD
};

/// [`MESHLET`] over the clusters of the scene's DAG (#385): each listed
/// instance's LOD cut for the camera chosen on the GPU in the meshlet
/// culling, every instance at the mesh's first level (no [`BENCH_LOD`]
/// split: the DAG is the level of detail). Reported next to
/// [`MESHLET_LOD`], the mesh LOD chain through the same culling, not
/// gated.
const MESHLET_DAG: Arm = Arm {
    name: "meshlet_dag",
    dag: true,
    ..MESHLET
};

/// [`MESHLET_DAG`] with the triangle stream: the cut's kept clusters
/// culled triangle by triangle into one stream. Reported next to
/// [`MESHLET_LOD_STREAM`] and [`MESHLET_DAG`], not gated.
const MESHLET_DAG_STREAM: Arm = Arm {
    name: "meshlet_dag_stream",
    stream: true,
    ..MESHLET_DAG
};

/// [`MESHLET_DAG`] plus the Hi-Z occlusion culling: the cut's clusters
/// through the two phases. Reported next to [`MESHLET_LOD_HIZ`], not
/// gated.
const MESHLET_DAG_HIZ: Arm = Arm {
    name: "meshlet_dag_hiz",
    occlusion: true,
    ..MESHLET_DAG
};

/// `linear` with the camera list split by mesh level (#126, [`BENCH_LOD`]):
/// the g-buffer draws each level's index range, and the caster lists draw
/// each caster's camera level ([`ShadowLod::Camera`], #373). Reported
/// next to `lod_full` and `linear` with the camera and shadow triangles of
/// all three, not gated.
const LOD: Arm = Arm {
    name: "lod",
    lod: true,
    ..arm("linear", FrameCulling::Linear, false)
};

/// [`LOD`] with the shadow views at level 0 ([`ShadowLod::Full`]): the
/// frame before #373, the in-run reference of the shadow levels.
const LOD_FULL: Arm = Arm {
    name: "lod_full",
    shadow_lod: ShadowLod::Full,
    ..LOD
};

/// The interleaved arms, in report order. Each compared pair (`off` /
/// `off_full`, `lod_full` / `lod`, `lod` / `linear`, `linear` / `auto`,
/// `auto` / `indirect`, `meshlet_nopx` / `meshlet`, `meshlet` /
/// `meshlet_stream`, `meshlet_lod_stream` / `meshlet_dag_stream`,
/// `meshlet_dag_stream` / `meshlet_dag_stream_flat`, `meshlet_dag_flat` /
/// `meshlet_dag`, `meshlet_dag` / `meshlet_lod`, `meshlet_lod` /
/// `indirect_lod`, `meshlet_lod_hiz` / `meshlet_dag_hiz`,
/// `meshlet_dag_hiz` / `meshlet_dag_hiz_flat`) sits side by side, so it runs back to back in every
/// round ([`round_order`]; on a scene without a DAG the `_dag` arms drop
/// out, which leaves `meshlet_lod_stream` / `meshlet_lod` side by side);
/// `occlusion` follows right after `indirect_lod`, the meshlets' Hi-Z
/// arms right after it.
pub(super) const ARMS: [Arm; 23] = [
    arm("off", FrameCulling::Off, false),
    arm("off_full", FrameCulling::Off, true),
    LOD_FULL,
    LOD,
    arm("linear", FrameCulling::Linear, false),
    arm("auto", FrameCulling::Auto, false),
    INDIRECT,
    MESHLET_NOPX,
    MESHLET,
    MESHLET_STREAM,
    MESHLET_LOD_STREAM,
    MESHLET_DAG_STREAM,
    MESHLET_DAG_STREAM_FLAT,
    MESHLET_DAG_FLAT,
    MESHLET_DAG,
    MESHLET_LOD,
    INDIRECT_LOD,
    OCCLUSION,
    MESHLET_HIZ,
    MESHLET_LOD_HIZ,
    MESHLET_DAG_HIZ,
    MESHLET_DAG_HIZ_FLAT,
    BVH,
];

/// The arms a scene with a cluster DAG runs besides its `_dag` arms: the
/// GPU paths the DAG is measured against (the full meshlets, the mesh LOD
/// chain through the same culling, its stream and Hi-Z variants, and the
/// compaction under both). The CPU-list arms would only repeat `dense`.
/// The arms themselves, not their names: a renamed arm stays in.
const DAG_REFERENCES: [Arm; 6] = [
    INDIRECT,
    MESHLET,
    MESHLET_LOD_STREAM,
    MESHLET_LOD,
    INDIRECT_LOD,
    MESHLET_LOD_HIZ,
];

/// The pairs whose per-round g-buffer ratios a scene with a cluster DAG
/// reports with their spread: each `_dag` arm against its mesh LOD chain
/// arm, the DAG against the compaction of the chain's levels, and each
/// walking `_dag` arm against its `_flat` reference.
pub(super) const DAG_PAIRS: [(Arm, Arm); 7] = [
    (MESHLET_DAG, MESHLET_LOD),
    (MESHLET_DAG_STREAM, MESHLET_LOD_STREAM),
    (MESHLET_DAG_HIZ, MESHLET_LOD_HIZ),
    (MESHLET_DAG, INDIRECT_LOD),
    (MESHLET_DAG, MESHLET_DAG_FLAT),
    (MESHLET_DAG_STREAM, MESHLET_DAG_STREAM_FLAT),
    (MESHLET_DAG_HIZ, MESHLET_DAG_HIZ_FLAT),
];

/// Whether `arm` runs on a scene with a cluster DAG (`dag`) or without
/// one: the `_dag` arms and [`DAG_REFERENCES`] on the first, every other
/// arm on the second.
pub(super) fn runs(arm: &Arm, dag: bool) -> bool {
    if dag {
        arm.dag
            || DAG_REFERENCES
                .iter()
                .any(|reference| reference.name == arm.name)
    } else {
        !arm.dag
    }
}

/// Block order of `round` on a scene with a cluster DAG or without one
/// (`dag`, see [`runs`]): its arms of [`ARMS`] forwards on even rounds,
/// backwards on odd ones — every arm once, the compared pairs back to
/// back, and neither side of a pair always first.
pub(super) fn round_order(round: usize, dag: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..ARMS.len())
        .filter(|&index| runs(&ARMS[index], dag))
        .collect();
    if !round.is_multiple_of(2) {
        order.reverse();
    }
    order
}
