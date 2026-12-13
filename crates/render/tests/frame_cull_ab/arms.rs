//! The interleaved arms of the frame A/B and their block order.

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
/// centre (`pixel`, on but in `meshlet_nopx`).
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
    /// TEMPORARY (#235): the Hi-Z tests dispatched over whole regions.
    pub(super) region: bool,
    /// TEMPORARY (#235): the late Hi-Z pass skips the meshlets' redraw.
    pub(super) skip_late: bool,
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
        region: false,
        skip_late: false,
    }
}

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
    region: false,
    skip_late: false,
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

/// TEMPORARY (#235): [`OCCLUSION`] with its tests dispatched over whole
/// regions, the in-run reference of the sized dispatches.
const OCCLUSION_RGN: Arm = Arm {
    name: "occlusion_rgn",
    region: true,
    ..OCCLUSION
};

/// TEMPORARY (#235): [`MESHLET_LOD_HIZ`] with its tests dispatched over
/// whole regions.
const MESHLET_LOD_HIZ_RGN: Arm = Arm {
    name: "meshlet_lod_hiz_rgn",
    region: true,
    ..MESHLET_LOD_HIZ
};

/// TEMPORARY (#235): [`MESHLET_LOD_HIZ`] without the late meshlet redraw
/// (a wrong image), the redraw's cost.
const MESHLET_LOD_HIZ_NOLATE: Arm = Arm {
    name: "meshlet_lod_hiz_nolate",
    skip_late: true,
    ..MESHLET_LOD_HIZ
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
/// `auto` / `indirect`, `meshlet_nopx` / `meshlet`, `meshlet_lod` /
/// `indirect_lod`) sits side by side, so it runs back to back in every
/// round ([`round_order`]); `occlusion` follows three blocks after
/// `indirect`, the meshlets' Hi-Z arms right after it.
pub(super) const ARMS: [Arm; 18] = [
    arm("off", FrameCulling::Off, false),
    arm("off_full", FrameCulling::Off, true),
    LOD_FULL,
    LOD,
    arm("linear", FrameCulling::Linear, false),
    arm("auto", FrameCulling::Auto, false),
    INDIRECT,
    MESHLET_NOPX,
    MESHLET,
    MESHLET_LOD,
    INDIRECT_LOD,
    OCCLUSION_RGN,
    OCCLUSION,
    MESHLET_HIZ,
    MESHLET_LOD_HIZ,
    MESHLET_LOD_HIZ_RGN,
    MESHLET_LOD_HIZ_NOLATE,
    BVH,
];

/// Block order of `round`: [`ARMS`] forwards on even rounds, backwards
/// on odd ones — every arm once, the compared pairs back to back, and
/// neither side of a pair always first.
pub(super) fn round_order(round: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..ARMS.len()).collect();
    if !round.is_multiple_of(2) {
        order.reverse();
    }
    order
}
