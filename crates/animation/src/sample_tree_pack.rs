//! Packs one [`crate::SkelTree`] into the GPU sample node tables.
//!
//! Blend weights and machine/switch cursors are evaluated on the host; the
//! kernel folds the already-weighted children.

use crate::freeform::freeform2d_weights_cached;
use crate::sample_gpu::{
    SAMPLE_CHILD_WORDS, SAMPLE_MAX_NODES, SAMPLE_NODE_BLEND1D, SAMPLE_NODE_BLEND2D,
    SAMPLE_NODE_CLIP, SAMPLE_NODE_FREEFORM, SAMPLE_NODE_MACHINE, SAMPLE_NODE_SWITCH,
    SamplePlayback,
};
use crate::sample_tables::push_f32;

/// One weighted child of a blend node: node index, weight bits, two pad words.
pub(crate) fn push_child(out: &mut SamplePlayback, node: u32, weight: f32) {
    out.children.push(node);
    push_f32(&mut out.children, weight);
    out.children.push(0);
    out.children.push(0);
}
use crate::tree_weights::{blend1d_weights, blend2d_weights};
use crate::{SkelTree, SkelTreePlayer, TreeNodeDef, fade_progress};

/// blend1d writes at most two child weights.
const BLEND1D_SLOTS: usize = 2;
/// blend2d writes at most four child weights.
const BLEND2D_SLOTS: usize = 4;

pub(crate) fn pack_tree(
    tree: &SkelTree,
    player: &SkelTreePlayer,
    leaf_clips: &[u32],
    out: &mut SamplePlayback,
) -> bool {
    if tree.nodes.is_empty() || tree.nodes.len() > SAMPLE_MAX_NODES {
        return false;
    }
    let mut leaves = 0usize;
    let mut machines = 0usize;
    let mut switches = 0usize;
    let mut freeforms = 0usize;
    for (index, node) in tree.nodes.iter().enumerate() {
        let child_offset = (out.children.len() as u32) / SAMPLE_CHILD_WORDS;
        match node {
            TreeNodeDef::Clip { .. } => {
                let Some(cursor) = player.leaves.get(leaves) else {
                    return false;
                };
                let Some(&clip) = leaf_clips.get(leaves) else {
                    return false;
                };
                leaves += 1;
                push_node(
                    out,
                    SAMPLE_NODE_CLIP,
                    clip,
                    0,
                    child_offset,
                    0,
                    cursor.time.get(),
                    cursor.weight.get(),
                    0.0,
                    0,
                    0,
                );
            }
            TreeNodeDef::Blend1d { axis, children } => {
                let Some(value) = player.params.get(*axis).copied() else {
                    return false;
                };
                if !value.is_finite() {
                    return false;
                }
                for child in children {
                    if child.node >= index || !child.position.is_finite() {
                        return false;
                    }
                }
                let mut weights = [(0usize, 0.0f32); BLEND1D_SLOTS];
                let filled = blend1d_weights(children, value, &mut weights);
                for (child, weight) in weights.iter().take(filled) {
                    push_child(out, children[*child].node as u32, *weight);
                }
                push_node(
                    out,
                    SAMPLE_NODE_BLEND1D,
                    0,
                    0,
                    child_offset,
                    filled as u32,
                    0.0,
                    0.0,
                    0.0,
                    0,
                    0,
                );
            }
            TreeNodeDef::Blend2d { axes, children } => {
                let Some(x) = player.params.get(axes[0]).copied() else {
                    return false;
                };
                let Some(y) = player.params.get(axes[1]).copied() else {
                    return false;
                };
                if !x.is_finite() || !y.is_finite() {
                    return false;
                }
                for child in children {
                    if child.node >= index
                        || !child.position[0].is_finite()
                        || !child.position[1].is_finite()
                    {
                        return false;
                    }
                }
                let mut weights = [(0usize, 0.0f32); BLEND2D_SLOTS];
                let filled = blend2d_weights(children, [x, y], &mut weights);
                for (child, weight) in weights.iter().take(filled) {
                    push_child(out, children[*child].node as u32, *weight);
                }
                push_node(
                    out,
                    SAMPLE_NODE_BLEND2D,
                    0,
                    0,
                    child_offset,
                    filled as u32,
                    0.0,
                    0.0,
                    0.0,
                    0,
                    0,
                );
            }
            TreeNodeDef::Freeform2d { axes, children } => {
                let Some(cache) = player.freeforms.get(freeforms) else {
                    return false;
                };
                freeforms += 1;
                let Some(x) = player.params.get(axes[0]).copied() else {
                    return false;
                };
                let Some(y) = player.params.get(axes[1]).copied() else {
                    return false;
                };
                if !x.is_finite() || !y.is_finite() {
                    return false;
                }
                let Some(slots) = freeform2d_weights_cached(cache, children, [x, y]) else {
                    return false;
                };
                let mut filled = 0u32;
                for (node, weight) in slots.as_slice() {
                    if *node >= index {
                        return false;
                    }
                    push_child(out, *node as u32, *weight);
                    filled += 1;
                }
                push_node(
                    out,
                    SAMPLE_NODE_FREEFORM,
                    0,
                    0,
                    child_offset,
                    filled,
                    0.0,
                    0.0,
                    0.0,
                    0,
                    0,
                );
            }
            TreeNodeDef::Machine { states, .. } => {
                let Some(cursor) = player.machines.get(machines) else {
                    return false;
                };
                machines += 1;
                if states.is_empty() || cursor.state >= states.len() {
                    return false;
                }
                let to = states[cursor.state];
                if to >= index {
                    return false;
                }
                let (from, progress) = match cursor.from {
                    Some(from) if from < states.len() && states[from] < index => (
                        states[from] as u32,
                        fade_progress(cursor.duration, cursor.elapsed),
                    ),
                    Some(_) => return false,
                    None => (u32::MAX, 1.0),
                };
                push_node(
                    out,
                    SAMPLE_NODE_MACHINE,
                    to as u32,
                    from,
                    child_offset,
                    0,
                    progress,
                    0.0,
                    0.0,
                    0,
                    0,
                );
            }
            TreeNodeDef::Switch { children, .. } => {
                let Some(cursor) = player.switches.get(switches) else {
                    return false;
                };
                switches += 1;
                if children.is_empty() || cursor.child >= children.len() {
                    return false;
                }
                let to = children[cursor.child];
                if to >= index {
                    return false;
                }
                let (from, progress) = match cursor.from {
                    Some(from) if from < children.len() && children[from] < index => (
                        children[from] as u32,
                        fade_progress(cursor.duration, cursor.elapsed),
                    ),
                    Some(_) => return false,
                    None => (u32::MAX, 1.0),
                };
                push_node(
                    out,
                    SAMPLE_NODE_SWITCH,
                    to as u32,
                    from,
                    child_offset,
                    0,
                    progress,
                    0.0,
                    0.0,
                    0,
                    0,
                );
            }
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_node(
    out: &mut SamplePlayback,
    kind: u32,
    a: u32,
    b: u32,
    child_offset: u32,
    child_count: u32,
    time: f32,
    weight: f32,
    extra: f32,
    tri_offset: u32,
    tri_count: u32,
) {
    out.nodes.push(kind);
    out.nodes.push(a);
    out.nodes.push(b);
    out.nodes.push(child_offset);
    out.nodes.push(child_count);
    push_f32(&mut out.nodes, time);
    push_f32(&mut out.nodes, weight);
    push_f32(&mut out.nodes, extra);
    out.nodes.push(tri_offset);
    out.nodes.push(tri_count);
    out.nodes.push(0);
    out.nodes.push(0);
    out.nodes.push(0);
    out.nodes.push(0);
    out.nodes.push(0);
    out.nodes.push(0);
}
