//! Attach-motion settling of the IK pre-pass: which attached objects' motion
//! validity survives a frame whose attach pass does not actually rotate their
//! GPU history.

use crate::antialias::MotionValidity;
use crate::ik::AttachPalette;
use crate::renderer::{Renderer3D, read_lock, write_lock};
use ornis_core::Entity;

/// Drops the motion validity of attached objects whose GPU history the
/// attach pass will not actually rotate this frame, then publishes the
/// staged attach slots and the settled validity map.
///
/// A palette the attach pass patches but no IK draw publishes still has
/// GPU history when the object was attached last frame: the prepass
/// copies its patched palette back into the previous-palette buffer.
/// Without that history the CPU previous palette does not know the
/// delta, so the motion stays invalid instead of reprojecting stale
/// data. An object that drew through an attach-patched palette last
/// frame but is not attached this frame gets no GPU copy now: unless an
/// IK draw publishes its palette, the CPU previous palette misses last
/// frame's delta and the motion must not reuse it.
pub(super) fn settle_attach_motion(
    renderer: &Renderer3D,
    ik_draws: &[Option<crate::ik::Shared<crate::ik::IkDraw>>],
    palettes: &std::collections::HashMap<Entity, AttachPalette>,
    mut attach_motion: std::collections::HashMap<Entity, MotionValidity>,
    staged_attach: std::collections::HashMap<Entity, u32>,
) {
    let published: std::collections::HashSet<u32> = ik_draws
        .iter()
        .flatten()
        .flat_map(|draw| draw.palette_slots.iter().copied())
        .collect();
    let previous_attach_palette = read_lock(&renderer.previous_attach_palette_slots);
    for (entity, validity) in attach_motion.iter_mut() {
        if let Some(palette) = palettes.get(entity)
            && !published.contains(&palette.slot)
            && !previous_attach_palette.contains_key(entity)
        {
            *validity = MotionValidity::Invalid;
        }
    }
    for entity in previous_attach_palette.keys() {
        let unpublished = palettes
            .get(entity)
            .is_some_and(|palette| !published.contains(&palette.slot));
        if !staged_attach.contains_key(entity) && unpublished {
            attach_motion.insert(*entity, MotionValidity::Invalid);
        }
    }
    drop(previous_attach_palette);
    *write_lock(&renderer.staged_attach_slots) = staged_attach;
    *write_lock(&renderer.attach_motion) = attach_motion;
}
