//! The interleaved arms of the frame A/B and their block order.

use ornis_render::FrameCulling;

/// One interleaved block kind: a culling mode, whether the instance
/// upload writes the whole frame as before the dirty runs (`off_full`,
/// the in-run reference of the upload), and whether the camera draw goes
/// through the GPU compaction and `draw_indexed_indirect` (`indirect`),
/// there split by the two-phase Hi-Z test (`occlusion`).
#[derive(Clone, Copy)]
pub(super) struct Arm {
    pub(super) name: &'static str,
    pub(super) mode: FrameCulling,
    pub(super) full_upload: bool,
    pub(super) indirect: bool,
    pub(super) occlusion: bool,
}

const fn arm(name: &'static str, mode: FrameCulling, full_upload: bool) -> Arm {
    Arm {
        name,
        mode,
        full_upload,
        indirect: false,
        occlusion: false,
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
};

/// [`INDIRECT`] plus the two-phase Hi-Z occlusion test (#233 M1): the
/// compacted camera list split against the previous and the current
/// depth pyramid. Reported next to `indirect`, not gated.
const OCCLUSION: Arm = Arm {
    name: "occlusion",
    occlusion: true,
    ..INDIRECT
};

/// The interleaved arms, in report order. Each compared pair (`off` /
/// `off_full`, `linear` / `auto`, `auto` / `indirect`, `indirect` /
/// `occlusion`) sits side by side, so it runs back to back in every round
/// ([`round_order`]).
pub(super) const ARMS: [Arm; 7] = [
    arm("off", FrameCulling::Off, false),
    arm("off_full", FrameCulling::Off, true),
    arm("linear", FrameCulling::Linear, false),
    arm("auto", FrameCulling::Auto, false),
    INDIRECT,
    OCCLUSION,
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
