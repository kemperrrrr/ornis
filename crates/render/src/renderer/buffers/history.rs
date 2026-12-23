//! Instance-history hand-off of the buffer store: a camera-filtered batch
//! takes the per-entity models out and restores them before the window batch
//! uploads again, so texture passes never reset the window view's motion.

use crate::renderer::{Renderer3D, write_lock};
use ornis_core::Entity;

impl Renderer3D {
    /// Takes the per-entity instance history out of the renderer.
    ///
    /// An upload without entity identities clears the history (motion cannot
    /// be matched), which is exactly what a camera-filtered batch does. A
    /// multi-camera path takes the history first and restores it before
    /// uploading the window batch again, so texture passes do not reset the
    /// window view's motion validity every frame.
    pub(crate) fn take_instance_history(&self) -> std::collections::HashMap<Entity, glam::Mat4> {
        std::mem::take(&mut *write_lock(&self.previous_instance_models))
    }

    /// Restores a history taken by [`Self::take_instance_history`].
    pub(crate) fn restore_instance_history(
        &self,
        history: std::collections::HashMap<Entity, glam::Mat4>,
    ) {
        *write_lock(&self.previous_instance_models) = history;
    }
}
