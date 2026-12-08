//! Culling debug overlay (#241): what the frame culled, drawn as lines over
//! the composited frame.
//!
//! Opt-in through [`Renderer3D::set_cull_debug`] (hosts read
//! [`crate::CULL_DEBUG_ENV`]). Every composite then records one more pass
//! over its target, without depth, drawing
//!
//! * a wire sphere per shared-batch slot, coloured by the verdict of the
//!   CPU culler's predicates under the frame camera: green in the camera
//!   list, red outside the frustum, yellow dropped by the distance or
//!   screen-size test (needs [`super::FrameCulling`] other than `Off`,
//!   which keeps no spheres);
//! * the frusta of the published shadow layers and cascades, in cyan;
//! * in magenta, the spheres the Hi-Z occlusion test culled this frame
//!   ([`Renderer3D::set_occlusion_culling`]), read straight from the GPU
//!   list: the CPU never learns them.
//!
//! The lines are drawn with the `ornis-gpu-cull-debug` shaders (Rust →
//! LLVM IR → WGSL). The pipelines are built on the first overlay frame, per
//! target format and sample count.

mod pipeline;
mod shape;

use glam::Mat4;
use wgpu::util::DeviceExt;

use pipeline::{CullDebugGpu, INSTANCE_COUNT_OFFSET, WORD_BYTES};
use shape::{
    DebugInstance, FRUSTUM_VERTICES, SHADOW_FRUSTUM, SPHERE_VERTICES, push_frustum,
    push_unit_sphere,
};

use super::Renderer3D;
use super::read_lock;

/// The overlay switch and its GPU side (built on first use).
#[derive(Default)]
pub(crate) struct CullDebug {
    enabled: bool,
    gpu: Option<CullDebugGpu>,
}

/// The CPU half of one overlay frame: line points and instances.
#[derive(Default)]
struct OverlayScene {
    /// The unit wire sphere, then twelve edges per frustum.
    points: Vec<[f32; 3]>,
    /// One instance per slot, then one unit instance per frustum.
    instances: Vec<DebugInstance>,
    /// Slot instances at the front of [`Self::instances`].
    spheres: u32,
    /// Frusta after the spheres.
    frusta: u32,
}

impl Renderer3D {
    /// Opt-in culling debug overlay (see the module docs); default off.
    pub fn set_cull_debug(&self, enabled: bool) {
        self.cull_debug_state().enabled = enabled;
    }

    /// Whether [`set_cull_debug`](Self::set_cull_debug) is on.
    pub fn cull_debug(&self) -> bool {
        self.cull_debug_state().enabled
    }

    /// The overlay state, recovered from a poisoned lock.
    fn cull_debug_state(&self) -> std::sync::MutexGuard<'_, CullDebug> {
        self.cull_debug
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Records the overlay over the composited `target` when switched on.
    pub(crate) fn record_cull_debug(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
    ) {
        let mut state = self.cull_debug_state();
        if !state.enabled {
            return;
        }
        let key = (target.texture().format(), target.texture().sample_count());
        if state.gpu.as_ref().is_none_or(|gpu| gpu.key != key) {
            state.gpu = Some(CullDebugGpu::new(device, key, &self.camera_buffer));
        }
        let Some(gpu) = state.gpu.as_ref() else {
            return;
        };
        let scene = self.overlay_scene();
        let hidden = self.hidden_draw(device, encoder, gpu);
        let points = vertex_buffer(device, "cull debug points", &scene.points);
        let instances = vertex_buffer(device, "cull debug instances", &scene.instances);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cull debug pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_vertex_buffer(0, points.slice(..));
        pass.set_pipeline(&gpu.bounds);
        pass.set_bind_group(0, &gpu.camera, &[]);
        pass.set_vertex_buffer(1, instances.slice(..));
        scene.draw(&mut pass);
        // Last: a hidden sphere is also in the camera's frustum, and its
        // magenta circles go over the green ones.
        if let Some((pipeline, group)) = hidden.as_ref() {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw_indirect(&gpu.hidden_args, 0);
        }
    }

    /// The classified spheres and the shadow frusta of the frame camera.
    fn overlay_scene(&self) -> OverlayScene {
        let view_proj = Mat4::from_cols_array_2d(&read_lock(&self.camera_cpu).view_proj);
        let mut scene = OverlayScene::default();
        push_unit_sphere(&mut scene.points);
        let cull = self.frame_cull_state();
        cull.verdicts(&view_proj, |sphere, verdict| {
            scene.instances.push(DebugInstance::of(sphere, verdict));
        });
        scene.spheres = scene.instances.len() as u32;
        for view in cull.shadow_views() {
            if push_frustum(&mut scene.points, &view) {
                scene.instances.push(DebugInstance::unit(SHADOW_FRUSTUM));
                scene.frusta += 1;
            }
        }
        scene
    }

    /// The hidden draw over this frame's Hi-Z culled list, with its
    /// instance count copied into the overlay's args; `None` when the
    /// occlusion test did not run this frame.
    fn hidden_draw<'gpu>(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        gpu: &'gpu CullDebugGpu,
    ) -> Option<(&'gpu wgpu::RenderPipeline, wgpu::BindGroup)> {
        let (list, (args, count_offset)) = self.occlusion_hidden()?;
        let culler = read_lock(&self.culler);
        let records = &culler.as_ref()?.src_buffer;
        let draw = gpu.hidden_draw(device, [&self.camera_buffer, records, &list])?;
        encoder.copy_buffer_to_buffer(
            &args,
            count_offset,
            &gpu.hidden_args,
            INSTANCE_COUNT_OFFSET,
            WORD_BYTES,
        );
        Some(draw)
    }
}

impl OverlayScene {
    /// Draws the spheres, then each frustum through its unit instance.
    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.spheres > 0 {
            pass.draw(0..SPHERE_VERTICES, 0..self.spheres);
        }
        for frustum in 0..self.frusta {
            let first = SPHERE_VERTICES + frustum * FRUSTUM_VERTICES;
            let instance = self.spheres + frustum;
            pass.draw(first..first + FRUSTUM_VERTICES, instance..instance + 1);
        }
    }
}

/// A vertex buffer holding `contents` (at least one element's bytes).
fn vertex_buffer<T: bytemuck::Pod + Default>(
    device: &wgpu::Device,
    label: &str,
    contents: &[T],
) -> wgpu::Buffer {
    let fallback = [T::default()];
    let contents = if contents.is_empty() {
        &fallback[..]
    } else {
        contents
    };
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(contents),
        usage: wgpu::BufferUsages::VERTEX,
    })
}
