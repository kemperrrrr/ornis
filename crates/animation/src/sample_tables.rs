//! Packs clip keys and per-root playback records for the GPU sample pass.
//!
//! The admission gate and the word constants live in [`crate::sample_gpu`].
//! This module only turns one clip or one skeleton's playback into the flat
//! tables the compute pass reads.

use glam::{Quat, Vec3};

use crate::sample_gpu::{
    SAMPLE_CLIP_WORDS, SAMPLE_INTERP_CUBIC, SAMPLE_INTERP_LINEAR, SAMPLE_INTERP_STEP,
    SAMPLE_QUAT_KEY_WORDS, SAMPLE_TRACK_WORDS, SAMPLE_VEC3_KEY_WORDS, SampleClipLibrary,
};
use crate::{Interpolation, JointTrs, KeyTrack, SkelClip};

/// One clip's packed span inside [`SampleClipLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedClip {
    /// Header index in the clip table.
    pub index: u32,
}

pub(crate) fn push_f32(out: &mut Vec<u32>, value: f32) {
    out.push(value.to_bits());
}

pub(crate) fn interp_tag<T>(interpolation: &Interpolation<T>) -> u32 {
    match interpolation {
        Interpolation::Linear => SAMPLE_INTERP_LINEAR,
        Interpolation::Step => SAMPLE_INTERP_STEP,
        Interpolation::Cubic { .. } => SAMPLE_INTERP_CUBIC,
    }
}

fn pack_vec3_keys(track: &KeyTrack<Vec3>, out: &mut Vec<u32>) -> (u32, u32) {
    let offset = (out.len() as u32) / SAMPLE_VEC3_KEY_WORDS;
    let (ins, outs) = cubic_tangents(&track.interpolation);
    for (index, key) in track.keys.iter().enumerate() {
        push_f32(out, key.time);
        push_f32(out, key.value.x);
        push_f32(out, key.value.y);
        push_f32(out, key.value.z);
        let incoming = tangent_or_zero(ins, index, Vec3::ZERO);
        let outgoing = tangent_or_zero(outs, index, Vec3::ZERO);
        push_f32(out, incoming.x);
        push_f32(out, incoming.y);
        push_f32(out, incoming.z);
        push_f32(out, 0.0);
        push_f32(out, outgoing.x);
        push_f32(out, outgoing.y);
        push_f32(out, outgoing.z);
        push_f32(out, 0.0);
    }
    (offset, track.keys.len() as u32)
}

fn pack_quat_keys(track: &KeyTrack<Quat>, out: &mut Vec<u32>) -> (u32, u32) {
    let offset = (out.len() as u32) / SAMPLE_QUAT_KEY_WORDS;
    let zero = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    let (ins, outs) = cubic_tangents(&track.interpolation);
    for (index, key) in track.keys.iter().enumerate() {
        push_f32(out, key.time);
        push_f32(out, key.value.x);
        push_f32(out, key.value.y);
        push_f32(out, key.value.z);
        push_f32(out, key.value.w);
        let incoming = tangent_or_zero(ins, index, zero);
        let outgoing = tangent_or_zero(outs, index, zero);
        push_f32(out, incoming.x);
        push_f32(out, incoming.y);
        push_f32(out, incoming.z);
        push_f32(out, incoming.w);
        push_f32(out, outgoing.x);
        push_f32(out, outgoing.y);
        push_f32(out, outgoing.z);
        push_f32(out, outgoing.w);
        out.push(0);
        out.push(0);
        out.push(0);
    }
    (offset, track.keys.len() as u32)
}

/// Cubic tangents of the interpolation, or none for linear and step tracks.
pub(crate) fn cubic_tangents<T>(interpolation: &Interpolation<T>) -> (Option<&[T]>, Option<&[T]>) {
    match interpolation {
        Interpolation::Cubic {
            in_tangents,
            out_tangents,
        } => (Some(in_tangents), Some(out_tangents)),
        Interpolation::Linear | Interpolation::Step => (None, None),
    }
}

/// Tangent at the key index, or zero when the track has none, as the packed key stores it.
pub(crate) fn tangent_or_zero<T: Copy>(tangents: Option<&[T]>, index: usize, zero: T) -> T {
    tangents
        .and_then(|values| values.get(index).copied())
        .unwrap_or(zero)
}

/// Packs one [`SkelClip`] into `library` and returns its clip index.
pub fn pack_sample_clip(clip: &SkelClip, library: &mut SampleClipLibrary) -> PackedClip {
    let index = (library.clips.len() as u32) / SAMPLE_CLIP_WORDS;
    let track_offset = (library.tracks.len() as u32) / SAMPLE_TRACK_WORDS;
    push_f32(&mut library.clips, clip.duration);
    library.clips.push(clip.tracks.len() as u32);
    library.clips.push(track_offset);
    library.clips.push(0);
    for track in &clip.tracks {
        let (t_off, t_count) = pack_vec3_keys(&track.translation, &mut library.vec3_keys);
        let (r_off, r_count) = pack_quat_keys(&track.rotation, &mut library.quat_keys);
        let (s_off, s_count) = pack_vec3_keys(&track.scale, &mut library.vec3_keys);
        library.tracks.push(track.joint.as_u32());
        library
            .tracks
            .push(interp_tag(&track.translation.interpolation));
        library
            .tracks
            .push(interp_tag(&track.rotation.interpolation));
        library.tracks.push(interp_tag(&track.scale.interpolation));
        library.tracks.push(t_off);
        library.tracks.push(t_count);
        library.tracks.push(r_off);
        library.tracks.push(r_count);
        library.tracks.push(s_off);
        library.tracks.push(s_count);
        library
            .tracks
            .push(u32::from(!track.translation.keys.is_empty()));
        library.tracks.push(
            u32::from(!track.rotation.keys.is_empty())
                | (u32::from(!track.scale.keys.is_empty()) << 1),
        );
    }
    PackedClip { index }
}

/// Packs rest joints into [`crate::sample_gpu::SAMPLE_JOINT_WORDS`]-word records.
pub fn pack_sample_rest(rest: &[JointTrs], out: &mut Vec<u32>) {
    for trs in rest {
        pack_joint(trs, out);
    }
}

pub(crate) fn pack_joint(trs: &JointTrs, out: &mut Vec<u32>) {
    push_f32(out, trs.translation.x);
    push_f32(out, trs.translation.y);
    push_f32(out, trs.translation.z);
    push_f32(out, 0.0);
    push_f32(out, trs.rotation.x);
    push_f32(out, trs.rotation.y);
    push_f32(out, trs.rotation.z);
    push_f32(out, trs.rotation.w);
    push_f32(out, trs.scale.x);
    push_f32(out, trs.scale.y);
    push_f32(out, trs.scale.z);
    push_f32(out, 0.0);
}
