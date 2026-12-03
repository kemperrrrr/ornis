//! Animation-clip assembly from glTF `animations[]` (design §4).
//!
//! Consumes sampler `input` times plus `output` TRS values per
//! `channel.target.path`; routes skinned nodes (joints of the imported
//! skins) to joint tracks and the rest to object tracks. `LINEAR` maps to
//! [`LoadedKeyTrack::linear`], `STEP` to [`LoadedKeyTrack::stepped`],
//! `CUBICSPLINE` to [`LoadedKeyTrack::cubic`] (the output accessor holds
//! `3N` entries per key — in-tangent, value, out-tangent — split into keys
//! plus the two tangent lanes); malformed cubic channels skip honestly with
//! a counter; morph-target `weights` channels assemble to object-track morph
//! tracks (documented in the crate skip-rules table).
//!
//! Clip containers mirror `ornis-animation` field-for-field (plain arrays,
//! no `glam` dependency — the same seam as [`LoadedSkin`](crate::LoadedSkin),
//! whose wiring feeds the animation builders): joint indices map through
//! `JointId::from_raw`, rotations are `(x, y, z, w)` unit quaternions,
//! object tracks address a [`NodeIdx`](crate::NodeIdx) into [`Model`](crate::Model).

use std::collections::HashMap;

use gltf::Document;
use gltf::animation::Property;
use gltf::animation::util::ReadOutputs;

use crate::ImportStats;
use crate::LoadedJointRest;
use crate::geom;
use crate::import::local_matrix;
use crate::model::NodeIdx;

/// Squared length below which a quaternion is treated as degenerate.
const DEGENERATE_LEN2: f32 = 1e-12;
/// Spatial components in a translation / scale key.
const VEC3_COMPONENTS: usize = 3;
/// Components in a quaternion key.
const QUAT_COMPONENTS: usize = 4;
/// Output entries per key in a `CUBICSPLINE` accessor (in-tangent, value,
/// out-tangent).
const CUBIC_STRIDE: usize = 3;

/// How to blend between the keys of a [`LoadedKeyTrack`].
///
/// Mirrors `ornis-animation` `Interpolation` field-for-field; the wiring
/// maps variants one-to-one (cubic tangents are per-second derivatives,
/// one entry per key, in key order).
#[derive(Debug, Clone, PartialEq)]
pub enum LoadedInterpolation<T> {
    /// Blend between surrounding keys (`lerp`/`slerp`).
    Linear,
    /// Hold the earlier key (glTF `STEP`).
    Step,
    /// Hermite blend between surrounding keys (glTF `CUBICSPLINE`).
    Cubic {
        /// Per-second in-tangent per key (`len == keys.len()`).
        in_tangents: Vec<T>,
        /// Per-second out-tangent per key (`len == keys.len()`).
        out_tangents: Vec<T>,
    },
}

/// One animation key: the channel value at `time` seconds from clip start.
///
/// Mirrors `ornis-animation` `Key`: keys inside a [`LoadedKeyTrack`] are
/// sorted by ascending `time` (input order is preserved verbatim).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadedKey<T> {
    /// Seconds from the clip start.
    pub time: f32,
    /// Channel value at `time` (`[f32; 3]` for translation/scale,
    /// `(x, y, z, w)` unit quaternion for rotation).
    pub value: T,
}

/// One sorted channel of keys (translation, rotation or scale).
///
/// Mirrors `ornis-animation` `KeyTrack`: an empty track on a joint channel
/// means the joint's rest value, on an object channel it means "leave untouched".
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedKeyTrack<T> {
    /// Keys sorted by ascending `time`.
    pub keys: Vec<LoadedKey<T>>,
    /// How to blend between keys.
    pub interpolation: LoadedInterpolation<T>,
}

impl<T> LoadedKeyTrack<T> {
    /// Builds a linearly blended track.
    pub fn linear(keys: Vec<LoadedKey<T>>) -> Self {
        Self {
            keys,
            interpolation: LoadedInterpolation::Linear,
        }
    }

    /// Builds a hold-previous track (glTF `STEP`).
    pub fn stepped(keys: Vec<LoadedKey<T>>) -> Self {
        Self {
            keys,
            interpolation: LoadedInterpolation::Step,
        }
    }

    /// Builds a Hermite track (glTF `CUBICSPLINE`): per-second tangents, one
    /// entry per key in key order (`in_tangents.len() == keys.len()` and
    /// `out_tangents.len() == keys.len()` by contract).
    pub fn cubic(keys: Vec<LoadedKey<T>>, in_tangents: Vec<T>, out_tangents: Vec<T>) -> Self {
        Self {
            keys,
            interpolation: LoadedInterpolation::Cubic {
                in_tangents,
                out_tangents,
            },
        }
    }
}

/// One joint channel of a [`LoadedSkelClip`]: sorted keys per transform lane.
///
/// Mirrors `ornis-animation` `JointTrack` field-for-field on `joint`: that
/// index maps through `JointId::from_raw` (skin order, same as
/// [`LoadedSkin::parents`](crate::LoadedSkin::parents)). `node` is the same
/// joint as a [`NodeIdx`] so spawn can bind the channel to the hierarchy.
/// Empty lanes read as the joint's authored rest (see
/// [`LoadedSkin::rest`](crate::LoadedSkin::rest)) so untracked joints hold
/// their rest pose instead of collapsing the chain.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedJointTrack {
    /// Animated joint index into the skin order (see [`node_to_joint_map`]).
    pub joint: u32,
    /// Model node of this joint.
    pub node: NodeIdx,
    /// Translation keys; empty means the joint's rest translation.
    pub translation: LoadedKeyTrack<[f32; 3]>,
    /// Rotation keys (`(x, y, z, w)` unit quaternions); empty means the rest
    /// rotation.
    pub rotation: LoadedKeyTrack<[f32; 4]>,
    /// Scale keys; empty means the joint's rest scale.
    pub scale: LoadedKeyTrack<[f32; 3]>,
}

/// Skeletal animation clip: duration plus per-joint tracks.
///
/// Mirrors `ornis-animation` `SkelClip` (which has no name lane either);
/// time wraps past `duration` by contract.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSkelClip {
    /// glTF animation name (`clip_{index}` fallback at assembly).
    pub name: String,
    /// Clip length in seconds (maximum input time over assembled keys).
    pub duration: f32,
    /// Per-joint tracks; first track per joint wins on duplicates.
    pub tracks: Vec<LoadedJointTrack>,
}

/// Object-space tracks for one animated node inside a [`LoadedAnimClip`].
///
/// Mirrors `ornis-animation` `AnimTrack` except the target: `node` is a
/// [`NodeIdx`] into [`Model::nodes`](crate::Model::nodes), including
/// mesh-less parents. Empty lanes mean "leave untouched" (so a node's
/// scale survives when no scale track exists).
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedAnimTrack {
    /// Animated model node.
    pub node: NodeIdx,
    /// Authored local transform of the node: the reset pose the track
    /// blends toward when weighted or crossfaded (glTF node transform).
    pub rest: LoadedJointRest,
    /// Translation keys; empty means "leave translation untouched".
    pub translation: LoadedKeyTrack<[f32; 3]>,
    /// Rotation keys; empty means "leave rotation untouched".
    pub rotation: LoadedKeyTrack<[f32; 4]>,
    /// Scale keys; empty means "leave scale untouched".
    pub scale: LoadedKeyTrack<[f32; 3]>,
    /// Morph-target weight keys (`weights` channel; glTF `LINEAR`/`STEP`/
    /// `CUBICSPLINE`); each key is a full per-target weight vector. Empty
    /// means "leave morph weights untouched". Morphs apply before skinning.
    pub morph_weights: LoadedKeyTrack<Vec<f32>>,
    /// Rest morph weights (`mesh.weights`, default `0`; blending target
    /// `rest + weight·(pose − rest)`); length == target count.
    pub rest_morph_weights: Vec<f32>,
}

/// Shareable object-animation clip: name, duration, loop flag plus tracks.
///
/// Mirrors `ornis-animation` `AnimClip` field-for-field; the loader always
/// sets `looping` (clips loop, players gate playback).
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedAnimClip {
    /// Human-readable label: glTF animation name, else `clip_{index}`.
    pub name: String,
    /// Clip length in seconds (maximum input time over assembled keys).
    pub duration: f32,
    /// Whether playback wraps (`true`: the loader convention).
    pub looping: bool,
    /// Per-node tracks in glTF document-node order. Each [`LoadedAnimTrack::node`]
    /// is a [`NodeIdx`](crate::NodeIdx), including mesh-less parents.
    pub tracks: Vec<LoadedAnimTrack>,
}

/// Authored local transform per glTF node index, decomposed the same way
/// as the model node transforms (so a rest pose matches its placement).
fn node_rests(document: &Document) -> HashMap<usize, LoadedJointRest> {
    document
        .nodes()
        .map(|node| {
            let (translation, rotation, scale) = geom::decompose(&local_matrix(&node.transform()));
            (
                node.index(),
                LoadedJointRest {
                    translation,
                    rotation,
                    scale,
                },
            )
        })
        .collect()
}

/// Builds the node→joint map from the document skins (first skin wins).
///
/// Mirrors the skin import source data (`skin.joints()` order): nodes that
/// are joints of a skin map to their joint position, everything else
/// animates as an object node. Skins without joints contribute nothing.
pub fn node_to_joint_map(document: &Document) -> HashMap<usize, usize> {
    let mut map = HashMap::new();
    for skin in document.skins() {
        for (position, node) in skin.joints().enumerate() {
            map.entry(node.index()).or_insert(position);
        }
    }
    map
}

/// Assembles one [`LoadedSkelClip`] plus one [`LoadedAnimClip`] per glTF
/// animation.
///
/// `node_to_joint` comes from [`node_to_joint_map`]: channels targeting
/// those nodes become [`LoadedJointTrack`]s, the rest become
/// [`LoadedAnimTrack`]s. `node_to_model` remaps the glTF document index to
/// a [`NodeIdx`]; a channel whose node is outside the imported scene is
/// skipped (it has no index to address).
///
/// Each clip `duration` is the maximum input time over its assembled keys.
/// A side with no tracks emits nothing; an animation with neither side
/// bumps [`ImportStats::skipped_clips`]. Well-formed `CUBICSPLINE` channels
/// assemble to cubic tracks; malformed ones (unreadable or count-mismatched
/// accessors, output count != `3`× input count) bump
/// [`ImportStats::skipped_cubicspline`]; `weights` morph channels assemble.
/// Other malformed channels (unreadable or count-mismatched accessors) skip
/// silently. Duplicate channels for the same node and path keep the first.
pub fn assemble_clips(
    document: &Document,
    buffers: &[Vec<u8>],
    node_to_joint: &HashMap<usize, usize>,
    node_to_model: &HashMap<usize, NodeIdx>,
    stats: &mut ImportStats,
) -> (Vec<LoadedSkelClip>, Vec<LoadedAnimClip>) {
    let rests = node_rests(document);
    let rest_morph = node_rest_morph_weights(document);
    let mut skel_clips = Vec::new();
    let mut anim_clips = Vec::new();
    for (index, animation) in document.animations().enumerate() {
        let name = animation
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| format!("clip_{index}"));
        let mut assembly = ClipAssembly::default();
        for channel in animation.channels() {
            let node = channel.target().node().index();
            let num_targets = morph_target_count(document, node);
            let Some(keys) = read_channel(&channel, buffers, stats, num_targets) else {
                continue;
            };
            assembly.push(node, keys, node_to_joint.contains_key(&node));
        }
        let (joint_tracks, object_tracks) =
            assembly.into_tracks(node_to_joint, node_to_model, &rests, &rest_morph);
        let duration = track_duration(&joint_tracks, &object_tracks);
        let mut emitted = false;
        if !joint_tracks.is_empty() {
            skel_clips.push(LoadedSkelClip {
                name: name.clone(),
                duration,
                tracks: joint_tracks,
            });
            emitted = true;
        }
        if !object_tracks.is_empty() {
            anim_clips.push(LoadedAnimClip {
                name,
                duration,
                looping: true,
                tracks: object_tracks,
            });
            emitted = true;
        }
        if !emitted {
            stats.skipped_clips += 1;
        }
    }
    (skel_clips, anim_clips)
}

/// Per-animation accumulator: at most one key track per node and path.
#[derive(Debug, Default)]
struct ClipAssembly {
    /// Node index → partial joint channels (only for skinned nodes).
    joints: HashMap<usize, JointPart>,
    /// Node index → partial object channels (only for unskinned nodes).
    entities: HashMap<usize, ObjectPart>,
    /// Node index → morph-weight track (`weights` path, object tracks).
    morphs: HashMap<usize, LoadedKeyTrack<Vec<f32>>>,
}

/// Partial joint channels for one node (each path filled at most once).
#[derive(Debug, Default)]
struct JointPart {
    /// Translation keys (`None` = path not seen).
    translation: Option<LoadedKeyTrack<[f32; 3]>>,
    /// Rotation keys (`None` = path not seen).
    rotation: Option<LoadedKeyTrack<[f32; 4]>>,
    /// Scale keys (`None` = path not seen).
    scale: Option<LoadedKeyTrack<[f32; 3]>>,
}

/// Partial object channels for one node (each path filled at most once).
#[derive(Debug, Default)]
struct ObjectPart {
    /// Translation keys (`None` = path not seen).
    translation: Option<LoadedKeyTrack<[f32; 3]>>,
    /// Rotation keys (`None` = path not seen).
    rotation: Option<LoadedKeyTrack<[f32; 4]>>,
    /// Scale keys (`None` = path not seen).
    scale: Option<LoadedKeyTrack<[f32; 3]>>,
}

/// One decoded channel, dispatched by target path.
#[derive(Debug)]
enum ChannelKeys {
    /// Translation keys.
    Translation(LoadedKeyTrack<[f32; 3]>),
    /// Rotation keys.
    Rotation(LoadedKeyTrack<[f32; 4]>),
    /// Scale keys.
    Scale(LoadedKeyTrack<[f32; 3]>),
    /// Morph-target weight keys (`weights` path; routed to object tracks).
    MorphWeights(LoadedKeyTrack<Vec<f32>>),
}

impl ClipAssembly {
    /// Pushes one decoded channel onto the routed side; duplicates for the
    /// same node and path keep the first (glTF forbids them, the loader
    /// stays panic-free regardless).
    fn push(&mut self, node: usize, keys: ChannelKeys, is_joint: bool) {
        match keys {
            ChannelKeys::Translation(track) => {
                if is_joint {
                    self.joints
                        .entry(node)
                        .or_default()
                        .translation
                        .get_or_insert(track);
                } else {
                    self.entities
                        .entry(node)
                        .or_default()
                        .translation
                        .get_or_insert(track);
                }
            }
            ChannelKeys::Rotation(track) => {
                if is_joint {
                    self.joints
                        .entry(node)
                        .or_default()
                        .rotation
                        .get_or_insert(track);
                } else {
                    self.entities
                        .entry(node)
                        .or_default()
                        .rotation
                        .get_or_insert(track);
                }
            }
            ChannelKeys::Scale(track) => {
                if is_joint {
                    self.joints
                        .entry(node)
                        .or_default()
                        .scale
                        .get_or_insert(track);
                } else {
                    self.entities
                        .entry(node)
                        .or_default()
                        .scale
                        .get_or_insert(track);
                }
            }
            // Morph `weights` always targets the mesh node (object track),
            // never a joint transform.
            ChannelKeys::MorphWeights(track) => {
                self.entities.entry(node).or_default();
                self.morphs.entry(node).or_insert(track);
            }
        }
    }

    /// Splits staged parts into joint and object tracks (both in ascending
    /// document-node order; joint indices resolve through `node_to_joint`,
    /// and both sides address [`NodeIdx`] through `node_to_model`).
    ///
    /// A staged node missing from `node_to_model` is outside the imported
    /// scene and is dropped here — it has no [`NodeIdx`] to address.
    fn into_tracks(
        self,
        node_to_joint: &HashMap<usize, usize>,
        node_to_model: &HashMap<usize, NodeIdx>,
        rests: &HashMap<usize, LoadedJointRest>,
        rest_morph: &HashMap<usize, Vec<f32>>,
    ) -> (Vec<LoadedJointTrack>, Vec<LoadedAnimTrack>) {
        let mut morphs = self.morphs;
        let mut staged: Vec<(usize, JointPart)> = self.joints.into_iter().collect();
        staged.sort_by_key(|(node, _)| *node);
        let mut joints = Vec::with_capacity(staged.len());
        for (node, part) in staged {
            let (Some(&joint), Some(&model_node)) =
                (node_to_joint.get(&node), node_to_model.get(&node))
            else {
                continue;
            };
            joints.push(LoadedJointTrack {
                // Empty joint channel = the joint's rest (NOT "untouched"
                // like object tracks): absent paths stay empty, and the wiring
                // reads them as the authored rest instead of collapsing the chain.
                joint: joint as u32,
                node: model_node,
                translation: part
                    .translation
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                rotation: part
                    .rotation
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                scale: part
                    .scale
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
            });
        }
        let mut staged: Vec<(usize, ObjectPart)> = self.entities.into_iter().collect();
        staged.sort_by_key(|(node, _)| *node);
        let mut entities = Vec::with_capacity(staged.len());
        for (node, part) in staged {
            let Some(&model_node) = node_to_model.get(&node) else {
                continue;
            };
            // Empty object channel = "leave untouched" (design §1.1): absent
            // paths stay empty tracks via the constructors below.
            entities.push(LoadedAnimTrack {
                node: model_node,
                rest: rests.get(&node).copied().unwrap_or_default(),
                translation: part
                    .translation
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                rotation: part
                    .rotation
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                scale: part
                    .scale
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                morph_weights: morphs
                    .remove(&node)
                    .unwrap_or_else(|| LoadedKeyTrack::linear(Vec::new())),
                rest_morph_weights: rest_morph.get(&node).cloned().unwrap_or_default(),
            });
        }
        // Morph-only nodes (no transform channels) still emit an object track.
        let mut morph_only: Vec<(usize, LoadedKeyTrack<Vec<f32>>)> = morphs.into_iter().collect();
        morph_only.sort_by_key(|(node, _)| *node);
        for (node, track) in morph_only {
            let Some(&model_node) = node_to_model.get(&node) else {
                continue;
            };
            entities.push(LoadedAnimTrack {
                node: model_node,
                rest: rests.get(&node).copied().unwrap_or_default(),
                translation: LoadedKeyTrack::linear(Vec::new()),
                rotation: LoadedKeyTrack::linear(Vec::new()),
                scale: LoadedKeyTrack::linear(Vec::new()),
                morph_weights: track,
                rest_morph_weights: rest_morph.get(&node).cloned().unwrap_or_default(),
            });
        }
        (joints, entities)
    }
}

/// Maximum key time over both track lists (`0.0` when all are empty).
fn track_duration(joints: &[LoadedJointTrack], objects: &[LoadedAnimTrack]) -> f32 {
    let mut max = 0.0f32;
    for track in joints {
        max = max.max(track_max(&track.translation.keys));
        max = max.max(track_max(&track.rotation.keys));
        max = max.max(track_max(&track.scale.keys));
    }
    for track in objects {
        max = max.max(track_max(&track.translation.keys));
        max = max.max(track_max(&track.rotation.keys));
        max = max.max(track_max(&track.scale.keys));
        max = max.max(track_max(&track.morph_weights.keys));
    }
    max
}

/// Maximum `time` over one key list (`0.0` when empty).
fn track_max<T>(keys: &[LoadedKey<T>]) -> f32 {
    keys.iter().map(|key| key.time).fold(0.0f32, f32::max)
}

/// Decodes one channel to path-dispatched keys (`None` = skip honestly).
///
/// Well-formed `CUBICSPLINE` channels assemble to cubic tracks (output
/// count `3`× input count, split per key as in-tangent, value,
/// out-tangent); malformed ones bump
/// [`ImportStats::skipped_cubicspline`]. Other unreadable or
/// count-mismatched accessors return `None` silently. Rotation outputs
/// decode through `into_f32` (normalized integers included) and normalize
/// values to unit length, falling back to identity on degenerate input —
/// never NaN (cubic tangents stay verbatim: they are derivatives, not
/// orientations).
fn read_channel(
    channel: &gltf::animation::Channel<'_>,
    buffers: &[Vec<u8>],
    stats: &mut ImportStats,
    num_targets: usize,
) -> Option<ChannelKeys> {
    // Accessor indices come from `Gltf::from_slice` validation, so the
    // `property()` / `interpolation()` / `node()` unwraps below only fire
    // on hand-built nonsense that validation already rejected as `Parse`.
    let sampler = channel.sampler();
    let cubic = matches!(
        sampler.interpolation(),
        gltf::animation::Interpolation::CubicSpline
    );
    let stepped = matches!(
        sampler.interpolation(),
        gltf::animation::Interpolation::Step
    );
    let reader = channel.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
    let times: Vec<f32> = reader.read_inputs()?.collect();
    if times.is_empty() {
        return None;
    }
    match channel.target().property() {
        Property::Translation => {
            let outputs = match reader.read_outputs() {
                Some(ReadOutputs::Translations(outputs)) => outputs,
                _ => {
                    if cubic {
                        stats.skipped_cubicspline += 1;
                    }
                    return None;
                }
            };
            let values: Vec<[f32; VEC3_COMPONENTS]> = outputs.collect();
            if cubic {
                let Some((keys, in_tangents, out_tangents)) = split_cubic_vec3(times, values)
                else {
                    stats.skipped_cubicspline += 1;
                    return None;
                };
                Some(ChannelKeys::Translation(LoadedKeyTrack::cubic(
                    keys,
                    in_tangents,
                    out_tangents,
                )))
            } else {
                check_counts(times.len(), values.len())?;
                let keys = times
                    .into_iter()
                    .zip(values)
                    .map(|(time, value)| LoadedKey { time, value })
                    .collect();
                Some(ChannelKeys::Translation(make_vec_track(keys, stepped)))
            }
        }
        Property::Scale => {
            let outputs = match reader.read_outputs() {
                Some(ReadOutputs::Scales(outputs)) => outputs,
                _ => {
                    if cubic {
                        stats.skipped_cubicspline += 1;
                    }
                    return None;
                }
            };
            let values: Vec<[f32; VEC3_COMPONENTS]> = outputs.collect();
            if cubic {
                let Some((keys, in_tangents, out_tangents)) = split_cubic_vec3(times, values)
                else {
                    stats.skipped_cubicspline += 1;
                    return None;
                };
                Some(ChannelKeys::Scale(LoadedKeyTrack::cubic(
                    keys,
                    in_tangents,
                    out_tangents,
                )))
            } else {
                check_counts(times.len(), values.len())?;
                let keys = times
                    .into_iter()
                    .zip(values)
                    .map(|(time, value)| LoadedKey { time, value })
                    .collect();
                Some(ChannelKeys::Scale(make_vec_track(keys, stepped)))
            }
        }
        Property::Rotation => {
            if !valid_rotation_output(&sampler.output()) {
                if cubic {
                    stats.skipped_cubicspline += 1;
                }
                return None;
            }
            let outputs = match reader.read_outputs() {
                Some(ReadOutputs::Rotations(outputs)) => outputs,
                _ => {
                    if cubic {
                        stats.skipped_cubicspline += 1;
                    }
                    return None;
                }
            };
            let values: Vec<[f32; QUAT_COMPONENTS]> = outputs.into_f32().collect();
            if cubic {
                let Some((keys, in_tangents, out_tangents)) = split_cubic_quat(times, values)
                else {
                    stats.skipped_cubicspline += 1;
                    return None;
                };
                Some(ChannelKeys::Rotation(LoadedKeyTrack::cubic(
                    keys,
                    in_tangents,
                    out_tangents,
                )))
            } else {
                check_counts(times.len(), values.len())?;
                let keys = times
                    .into_iter()
                    .zip(values)
                    .map(|(time, value)| LoadedKey {
                        time,
                        value: normalize_quat(value),
                    })
                    .collect();
                Some(ChannelKeys::Rotation(make_quat_track(keys, stepped)))
            }
        }
        Property::MorphTargetWeights => {
            let outputs = match reader.read_outputs() {
                Some(ReadOutputs::MorphTargetWeights(weights)) => {
                    weights.into_f32().collect::<Vec<f32>>()
                }
                _ => {
                    if cubic {
                        stats.skipped_cubicspline += 1;
                    }
                    return None;
                }
            };
            read_morph_weights(outputs, times, stats, cubic, stepped, num_targets)
        }
    }
}

/// Decodes a `weights` (morph) channel.
///
/// Output accessor holds `num_targets` scalars per key (×3 for `CUBICSPLINE`
/// in-tangent/value/out-tangent order). `LINEAR`/`STEP`/`CUBICSPLINE` mirror
/// the transform policy; malformed `CUBICSPLINE` counts bump
/// [`ImportStats::skipped_cubicspline`]; other malformed outputs skip.
/// `num_targets == 0` skips. Each key is a full per-target weight vector.
fn read_morph_weights(
    outputs: Vec<f32>,
    times: Vec<f32>,
    stats: &mut ImportStats,
    cubic: bool,
    stepped: bool,
    num_targets: usize,
) -> Option<ChannelKeys> {
    if num_targets == 0 {
        return None;
    }
    let times_len = times.len();
    if cubic {
        // 3·num_targets scalars per key.
        let stride = num_targets * CUBIC_STRIDE;
        if outputs.len() != times_len * stride {
            stats.skipped_cubicspline += 1;
            return None;
        }
        let mut keys = Vec::with_capacity(times_len);
        let mut in_tangents = Vec::with_capacity(times_len);
        let mut out_tangents = Vec::with_capacity(times_len);
        for (key_time, chunk) in times.into_iter().zip(outputs.chunks_exact(stride)) {
            let mut in_t = vec![0.0f32; num_targets];
            let mut val = vec![0.0f32; num_targets];
            let mut out_t = vec![0.0f32; num_targets];
            in_t.copy_from_slice(&chunk[0..num_targets]);
            val.copy_from_slice(&chunk[num_targets..num_targets * 2]);
            out_t.copy_from_slice(&chunk[num_targets * 2..num_targets * 3]);
            in_tangents.push(in_t);
            keys.push(LoadedKey {
                time: key_time,
                value: val,
            });
            out_tangents.push(out_t);
        }
        Some(ChannelKeys::MorphWeights(LoadedKeyTrack::cubic(
            keys,
            in_tangents,
            out_tangents,
        )))
    } else {
        if outputs.len() != times_len * num_targets {
            return None;
        }
        let keys = times
            .into_iter()
            .zip(outputs.chunks_exact(num_targets))
            .map(|(time, value)| LoadedKey {
                time,
                value: value.to_vec(),
            })
            .collect();
        Some(ChannelKeys::MorphWeights(if stepped {
            LoadedKeyTrack::stepped(keys)
        } else {
            LoadedKeyTrack::linear(keys)
        }))
    }
}

/// `num_targets` for a morph `weights` channel on `node`: total morph targets
/// across the node's mesh primitives (glTF: same count on every primitive).
fn morph_target_count(document: &Document, node_index: usize) -> usize {
    let Some(node) = document.nodes().nth(node_index) else {
        return 0;
    };
    let Some(mesh) = node.mesh() else {
        return 0;
    };
    mesh.primitives()
        .map(|primitive| primitive.morph_targets().len())
        .max()
        .unwrap_or(0)
}

/// Rest morph weights (`mesh.weights`, default `0`) per glTF node index.
fn node_rest_morph_weights(document: &Document) -> HashMap<usize, Vec<f32>> {
    let mut map = HashMap::new();
    for node in document.nodes() {
        let Some(mesh) = node.mesh() else {
            continue;
        };
        let target_count = mesh
            .primitives()
            .map(|primitive| primitive.morph_targets().len())
            .max()
            .unwrap_or(0);
        let mut weights = mesh.weights().map(<[f32]>::to_vec).unwrap_or_default();
        weights.resize(target_count, 0.0);
        weights.truncate(target_count);
        map.insert(node.index(), weights);
    }
    map
}

/// Width guard before `read_outputs`: rotation storage outside the decodable
/// set would hit the backend `unreachable!()`, so a hostile file skips here.
fn valid_rotation_output(output: &gltf::accessor::Accessor<'_>) -> bool {
    use gltf::accessor::DataType;
    matches!(
        output.data_type(),
        DataType::I8 | DataType::U8 | DataType::I16 | DataType::U16 | DataType::F32
    )
}

/// Input/output count agreement; `None` (skip) on mismatch or empty output.
fn check_counts(inputs: usize, outputs: usize) -> Option<()> {
    if outputs == 0 || inputs != outputs {
        None
    } else {
        Some(())
    }
}

/// One split `CUBICSPLINE` stream: keys plus per-second tangent lanes.
type CubicSplit<T> = (Vec<LoadedKey<T>>, Vec<T>, Vec<T>);

/// Splits one `CUBICSPLINE` translation/scale output stream into keys plus
/// per-second tangent lanes.
///
/// The accessor holds `3N` entries per key in (in-tangent, value,
/// out-tangent) order; `None` on count mismatch (the caller counts the
/// skip).
fn split_cubic_vec3(
    times: Vec<f32>,
    values: Vec<[f32; VEC3_COMPONENTS]>,
) -> Option<CubicSplit<[f32; 3]>> {
    if values.len() != times.len() * CUBIC_STRIDE {
        return None;
    }
    let mut keys = Vec::with_capacity(times.len());
    let mut in_tangents = Vec::with_capacity(times.len());
    let mut out_tangents = Vec::with_capacity(times.len());
    for (key, triple) in times.into_iter().zip(values.chunks_exact(CUBIC_STRIDE)) {
        in_tangents.push(triple[0]);
        keys.push(LoadedKey {
            time: key,
            value: triple[1],
        });
        out_tangents.push(triple[2]);
    }
    Some((keys, in_tangents, out_tangents))
}

/// Splits one `CUBICSPLINE` rotation output stream into keys plus verbatim
/// tangent lanes; values normalize to unit length (identity fallback, as in
/// the linear path), tangents stay raw derivatives.
fn split_cubic_quat(
    times: Vec<f32>,
    values: Vec<[f32; QUAT_COMPONENTS]>,
) -> Option<CubicSplit<[f32; 4]>> {
    if values.len() != times.len() * CUBIC_STRIDE {
        return None;
    }
    let mut keys = Vec::with_capacity(times.len());
    let mut in_tangents = Vec::with_capacity(times.len());
    let mut out_tangents = Vec::with_capacity(times.len());
    for (key, triple) in times.into_iter().zip(values.chunks_exact(CUBIC_STRIDE)) {
        in_tangents.push(triple[0]);
        keys.push(LoadedKey {
            time: key,
            value: normalize_quat(triple[1]),
        });
        out_tangents.push(triple[2]);
    }
    Some((keys, in_tangents, out_tangents))
}

/// Builds a translation/scale track through the constructors only.
fn make_vec_track(keys: Vec<LoadedKey<[f32; 3]>>, stepped: bool) -> LoadedKeyTrack<[f32; 3]> {
    if stepped {
        LoadedKeyTrack::stepped(keys)
    } else {
        LoadedKeyTrack::linear(keys)
    }
}

/// Builds a rotation track through the constructors only.
fn make_quat_track(keys: Vec<LoadedKey<[f32; 4]>>, stepped: bool) -> LoadedKeyTrack<[f32; 4]> {
    if stepped {
        LoadedKeyTrack::stepped(keys)
    } else {
        LoadedKeyTrack::linear(keys)
    }
}

/// Normalizes a raw `(x, y, z, w)` quaternion, identity on degenerate input.
fn normalize_quat(raw: [f32; 4]) -> [f32; 4] {
    let length_squared: f32 = raw.iter().map(|component| component * component).sum();
    if length_squared.is_finite() && length_squared > DEGENERATE_LEN2 {
        let length = length_squared.sqrt();
        [
            raw[0] / length,
            raw[1] / length,
            raw[2] / length,
            raw[3] / length,
        ]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}
