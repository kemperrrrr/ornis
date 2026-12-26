//! Pose transition helper used by the offline fixture study.
use super::super::super::super::{Skeleton, palette_from_locals, sample_locals};
use ornis_animation::{JointTrs, SkelClip};

pub(super) fn blended_palette(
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
