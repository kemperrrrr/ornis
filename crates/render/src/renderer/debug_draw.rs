//! GPU side of the debug draw overlay (#163): one line list over the
//! composited frame, depth-tested or drawn over everything.
//!
//! The CPU queue is [`crate::debug_draw::DebugDraw`]; this module owns its
//! handle in the renderer and the built-in visualizations, while
//! [`gpu`] holds the pipelines and vertex layout. A disabled queue records
//! nothing at all, so the frame is bit-for-bit the one without debug draw.
//! The depth-tested half needs the opaque depth view of the frame at the
//! target's sample count (the composite carries it in
//! [`CompositeInputs::depth`](super::CompositeInputs::depth)); under MSAA
//! there is no single-sample depth resolve, so only the over-everything
//! half is recorded there.

mod gpu;

use glam::{Mat4, Vec3};

use super::{CompositeInputs, Renderer3D, read_lock};
use crate::debug_draw::{
    DebugDepth, DebugDraw, DebugLine, aabb_edges, frustum_corners_ex, frustum_edges,
};
use gpu::{DebugDrawGpu, LineBatch, debug_vertices};

/// Color of the frame camera's frustum.
const CAMERA_FRUSTUM: [f32; 4] = [0.2, 0.9, 1.0, 1.0];
/// Color of one CSM/shadow cascade frustum.
const CSM_CASCADE: [f32; 4] = [1.0, 0.55, 0.1, 1.0];

/// The debug draw queue plus its lazily built GPU pipelines.
#[derive(Default)]
pub(crate) struct DebugDrawOverlay {
    /// Shared CPU queue (also handed out as the ECS resource).
    draw: DebugDraw,
    /// Pipelines for the first target format/sample count seen.
    gpu: Option<DebugDrawGpu>,
}

impl Renderer3D {
    /// Replaces the debug draw handle this renderer drains; default is a
    /// disabled queue (no pass recorded, frame unchanged).
    pub fn set_debug_draw(&self, draw: DebugDraw) {
        self.debug_draw_state().draw = draw;
    }

    /// The overlay state, recovered from a poisoned lock.
    fn debug_draw_state(&self) -> std::sync::MutexGuard<'_, DebugDrawOverlay> {
        self.debug_draw
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Records the debug line list over the composited target when the
    /// queue is enabled.
    pub(crate) fn record_debug_draw(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        inputs: &CompositeInputs<'_>,
    ) {
        let mut overlay = self.debug_draw_state();
        if !overlay.draw.enabled() {
            return;
        }
        let key = (
            inputs.target.texture().format(),
            inputs.target.texture().sample_count(),
        );
        if overlay.gpu.as_ref().is_none_or(|gpu| gpu.key != key) {
            overlay.gpu = Some(DebugDrawGpu::new(
                device,
                key,
                &self.camera_buffer,
                self.large_world.depth.depth_compare_equal(),
            ));
        }
        // The pass target is single-sample, so a depth view of another
        // sample count cannot be attached (the pool has no depth resolve);
        // it must also match the target extent.
        let size = inputs.target.texture().size();
        let depth = inputs.depth.filter(|view| {
            let depth = view.texture();
            depth.sample_count() == key.1
                && depth.format() == gpu::DEPTH_FORMAT
                && depth.width() == size.width
                && depth.height() == size.height
        });
        let lines = self.debug_lines(&overlay.draw);
        let (vertices, depth_vertices) = debug_vertices(&lines, depth.is_some());
        if let Some(gpu) = overlay.gpu.as_ref() {
            gpu.record(
                device,
                encoder,
                &LineBatch {
                    target: inputs.target,
                    depth,
                    vertices: &vertices,
                    depth_vertices,
                },
            );
        }
        overlay.draw.advance(self.frame_dt_seconds());
    }

    /// Queued primitives plus the enabled built-in visualizations: the frame
    /// camera's frustum, the CSM/shadow cascade frusta, and the AABBs of the
    /// slots the camera culler kept or dropped.
    fn debug_lines(&self, draw: &DebugDraw) -> Vec<DebugLine> {
        let mut lines = draw.lines();
        if self.camera_relative() {
            for line in &mut lines {
                line.from = self.uploaded_point(line.from);
                line.to = self.uploaded_point(line.to);
            }
        }
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        if draw.shows_camera_frustum() {
            push_frustum(
                &mut lines,
                &view_proj,
                CAMERA_FRUSTUM,
                self.large_world.depth.is_reverse(),
                self.camera_has_infinite_far(),
            );
        }
        let cull = self
            .frame_cull
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if draw.shows_csm_cascades() {
            for view in cull.shadow_views() {
                push_frustum(&mut lines, &view, CSM_CASCADE, false, false);
            }
        }
        if draw.shows_cull_aabbs() {
            cull.verdicts(&view_proj, |(center, radius), verdict| {
                let color = verdict.color();
                for [from, to] in
                    aabb_edges(center - Vec3::splat(radius), center + Vec3::splat(radius))
                {
                    lines.push(DebugLine {
                        from,
                        to,
                        color,
                        depth: DebugDepth::Always,
                    });
                }
            });
        }
        lines
    }
}

/// Appends the twelve edges of `view_proj`'s frustum in `color`, drawn over
/// everything; nothing for a singular matrix.
fn push_frustum(
    lines: &mut Vec<DebugLine>,
    view_proj: &Mat4,
    color: [f32; 4],
    reverse_z: bool,
    infinite_far: bool,
) {
    let Some(corners) = frustum_corners_ex(view_proj, reverse_z, infinite_far) else {
        return;
    };
    for [from, to] in frustum_edges(&corners) {
        lines.push(DebugLine {
            from,
            to,
            color,
            depth: DebugDepth::Always,
        });
    }
}
