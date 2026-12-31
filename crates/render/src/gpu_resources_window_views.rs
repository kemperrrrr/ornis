//! Multi-camera window views (#490): per-frame pass list, layer filtering,
//! and per-view recording for textured and plain frame plans.

use std::collections::HashMap;
use std::sync::Mutex;

use glam::{Mat4, Vec3};
use ornis_assets::scene::CameraTextureDesc;
use ornis_core::SmartStore;

use super::{
    FrameCommandBuffers, GpuFrameState, TexturedMaterials, camera_entries, custom_draw_items,
    mixed_draws, texture_cameras,
};
use crate::antialias::MotionValidity;
use crate::camera::{CameraView, camera_view_projection};
use crate::frame_exec::BufferRenderContext;
use crate::mesh::Mesh;
use crate::render_targets::{CameraPass, WindowCamera, window_cameras};
use crate::renderer::{InstanceData, StagedCustomMesh};

/// Window camera passes of the frame and the per-object batch they filter.
///
/// `RenderSubmit` fills it and `RenderPresent` draws the passes in order.
/// Installed by [`super::install_gpu_resources`] for every host, textured or
/// not: several window cameras per frame (#490) are not a textured-material
/// feature.
#[derive(Default)]
pub struct WindowFrame(pub(super) Mutex<WindowFrameData>);

/// What one frame leaves for the window pass loop.
///
/// `passes` empty (or one primary pass without a viewport) is the classic
/// single interactive view: `RenderPresent` takes the unchanged fast path
/// and never reads the batch. The records are kept only when a pass filters
/// by layer, so the common frame copies nothing; `sphere_count` is always
/// recorded so a multi-view frame without layer masks still draws spheres.
#[derive(Default)]
pub(super) struct WindowFrameData {
    /// Window camera passes in draw order.
    pub(super) passes: Vec<WindowCamera>,
    /// Per-object records of the frame (spheres then customs).
    pub(super) instances: Vec<InstanceData>,
    /// Entity of each record, parallel to `instances`.
    pub(super) entities: Vec<ornis_core::Entity>,
    /// Motion validity of each record, parallel to `instances`.
    pub(super) motion: Vec<MotionValidity>,
    /// Layer of every drawn entity.
    pub(super) entity_layers: HashMap<ornis_core::Entity, u8>,
    /// Number of sphere records at the front of `instances`: the customs
    /// follow them and keep their slots whatever a camera filters out.
    pub(super) sphere_count: u32,
    /// Placed fog volumes of the frame, evaluated per window camera position.
    pub(super) fog_volumes: Vec<ornis_assets::PlacedFogVolume>,
    /// Frame order of `fog_volumes` by `(priority, stable_id)`, sorted once per frame.
    pub(super) fog_order: Vec<usize>,
    /// Scene lights of the frame for directional sun inscattering.
    pub(super) fog_lights: Vec<ornis_assets::scene::LightDesc>,
}

/// Borrowed per-object batch published to [`WindowFrame`] after staging.
pub(super) struct WindowBatchRef<'a> {
    pub(super) instances: &'a [InstanceData],
    pub(super) entities: &'a [ornis_core::Entity],
    pub(super) motion: &'a [MotionValidity],
    pub(super) sphere_count: u32,
}

/// Frame batch and destination of the window camera passes.
#[derive(Clone, Copy)]
pub(super) struct WindowViewInputs<'a> {
    /// GPU device for command encoders and filtered uploads.
    pub(super) device: &'a wgpu::Device,
    /// GPU queue for camera uniform updates and per-view submissions.
    pub(super) queue: &'a wgpu::Queue,
    /// Presented target the passes draw into.
    pub(super) target: &'a wgpu::TextureView,
    /// Handover sink for the recorded command buffers.
    pub(super) buffers: &'a FrameCommandBuffers,
    /// Staged custom meshes of the frame.
    pub(super) customs: &'a [StagedCustomMesh],
    /// Shared sphere mesh.
    pub(super) mesh: &'a Mesh,
    /// Sphere instances at the front of the per-object buffer.
    pub(super) instance_count: u32,
}

/// Camera passes and window views of one frame.
pub(super) struct FrameCameras {
    /// Texture cameras in draw order.
    pub(super) texture: Vec<CameraPass>,
    /// Distinct output textures they render into.
    pub(super) textures: Vec<CameraTextureDesc>,
    /// Window cameras in draw order.
    pub(super) window: Vec<WindowCamera>,
    /// Interactive orbit view of the frame.
    pub(super) orbit: CameraView,
    /// Its view-projection at the primary window camera's region aspect.
    pub(super) main: (Mat4, Vec3),
}

/// Reads the `Camera` lane once into both kinds of passes.
///
/// The primary window camera is the interactive view: its `viewport` decides
/// the aspect of `main`, the projection decal culling and CSM are built from.
pub(super) fn frame_cameras(
    store: &SmartStore,
    orbit: &crate::camera::OrbitCamera,
    surface: (u32, u32),
) -> FrameCameras {
    let entries = camera_entries(store);
    let (texture, textures) = texture_cameras(&entries);
    let orbit = orbit.view_parameters();
    let window = window_cameras(&entries, surface, &orbit);
    let size = window
        .iter()
        .find(|pass| pass.primary)
        .map_or(surface, |pass| pass.size(surface));
    FrameCameras {
        texture,
        textures,
        window,
        orbit,
        main: camera_view_projection(&orbit, size),
    }
}

/// Whether the frame needs the per-pass loop instead of the single
/// interactive view: more than one camera, a region, a layer mask, or a
/// surviving non-primary camera whose authored view differs from `orbit`.
pub(super) fn needs_multi_view(passes: &[WindowCamera]) -> bool {
    passes.len() > 1
        || passes
            .iter()
            .any(|pass| pass.viewport.is_some() || !pass.sees_all() || !pass.primary)
}

/// Whether `pass` sees `entity`, drawn on `layers` (a missing entry is
/// layer 0).
fn pass_sees(
    pass: &WindowCamera,
    layers: &HashMap<ornis_core::Entity, u8>,
    entity: ornis_core::Entity,
) -> bool {
    pass.sees(layers.get(&entity).copied().unwrap_or(0))
}

/// Sphere instance records of the frame visible to `pass`.
fn filtered_instances(pass: &WindowCamera, data: &WindowFrameData) -> Vec<InstanceData> {
    data.instances
        .iter()
        .take(data.sphere_count as usize)
        .zip(&data.entities)
        .filter(|(_, entity)| pass_sees(pass, &data.entity_layers, **entity))
        .map(|(instance, _)| *instance)
        .collect()
}

/// Plain custom draws of `staged` visible to a camera.
///
/// The untextured half of [`mixed_draws`]: a host without textured material
/// state draws every custom through the plain pipeline, so only the layer
/// filter applies.
fn visible_customs<'a>(
    staged: &'a [StagedCustomMesh],
    base_slot: u32,
    visible: &dyn Fn(ornis_core::Entity) -> bool,
) -> Vec<crate::renderer::CustomGbufferDraw<'a>> {
    staged
        .iter()
        .zip(custom_draw_items(staged, base_slot))
        .filter(|(entry, _)| visible(entry.entity))
        .map(|(_, draw)| draw)
        .collect()
}

/// Draws every window camera pass in order, each confined to its region.
///
/// `record` records one pass against the already-set camera and window
/// view; it receives the pass and the number of sphere instances to draw.
/// Passes after the first load the target instead of clearing it, so an
/// overlapping camera draws over the earlier view instead of erasing it. A
/// pass with a layer mask re-uploads the filtered batch; the full batch and
/// the motion history are restored afterwards, exactly like the texture
/// camera passes.
fn render_window_views(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    fs: &mut GpuFrameState,
    data: &WindowFrameData,
    mut record: impl FnMut(&mut GpuFrameState, &WindowCamera, u32),
) {
    let history = fs.renderer.take_instance_history();
    let mut filtered = false;
    for (index, pass) in data.passes.iter().enumerate() {
        let gpu_vp = fs.renderer.adapt_world_view_proj(pass.view_proj, pass.eye);
        fs.renderer
            .set_camera(queue, &gpu_vp.to_cols_array_2d(), pass.eye.to_array());
        super::apply_scene_fog_at(
            &fs.renderer,
            &data.fog_volumes,
            &data.fog_order,
            &data.fog_lights,
            pass.eye,
        );
        let count = if pass.sees_all() {
            fs.renderer.upload_instances_with_motion_flags(
                device,
                queue,
                &data.instances,
                &data.motion,
                &data.entities,
            );
            filtered = false;
            data.sphere_count
        } else {
            let instances = filtered_instances(pass, data);
            let count = instances.len() as u32;
            fs.renderer.upload_instances(device, queue, &instances);
            filtered = true;
            count
        };
        fs.renderer.set_window_view(pass.viewport, index > 0);
        record(fs, pass, count);
    }
    fs.renderer.set_window_view(None, false);
    fs.renderer.restore_instance_history(history);
    if filtered {
        fs.renderer.upload_instances_with_motion_flags(
            device,
            queue,
            &data.instances,
            &data.motion,
            &data.entities,
        );
    }
}

/// Records the window camera passes of a textured frame plan.
///
/// Texture cameras already ran, so the material table holds their outputs.
pub(super) fn draw_window_views_textured(
    fs: &mut GpuFrameState,
    state: &TexturedMaterials,
    data: &WindowFrameData,
    inputs: WindowViewInputs<'_>,
) {
    let WindowViewInputs {
        device,
        queue,
        target,
        buffers,
        customs,
        mesh,
        instance_count,
    } = inputs;
    render_window_views(device, queue, fs, data, |fs, pass, count| {
        let (customs, textured_draws) = mixed_draws(customs, instance_count, state, &|entity| {
            pass_sees(pass, &data.entity_layers, entity)
        });
        let GpuFrameState { renderer, frame3d } = fs;
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("window camera view"),
        });
        renderer.clear_textured_draw_error();
        let result = frame3d.render_textured(
            crate::render_backend::RenderContext {
                device,
                queue,
                encoder: &mut encoder,
                target,
            },
            renderer,
            mesh,
            count,
            &customs,
            &textured_draws,
        );
        renderer.finish_textured_draw_present();
        match result {
            Ok(()) => {
                buffers
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(encoder.finish());
                // Submit per view like the texture camera passes: the camera
                // uniform and the instance buffer are shared, so the next
                // view's writes must not land before this one runs.
                buffers.flush(queue);
            }
            Err(error) => eprintln!("ornis: window camera view skipped: {error}"),
        }
    });
}

/// Records the window camera passes of a plain frame plan.
pub(super) fn draw_window_views_plain(
    fs: &mut GpuFrameState,
    data: &WindowFrameData,
    inputs: WindowViewInputs<'_>,
) {
    let WindowViewInputs {
        device,
        queue,
        target,
        buffers,
        customs,
        mesh,
        instance_count,
    } = inputs;
    render_window_views(device, queue, fs, data, |fs, pass, count| {
        let customs = visible_customs(customs, instance_count, &|entity| {
            pass_sees(pass, &data.entity_layers, entity)
        });
        let GpuFrameState { renderer, frame3d } = fs;
        let context = BufferRenderContext {
            device,
            queue,
            target,
            renderer,
            mesh,
            instance_count: count,
            buffers,
            customs: &customs,
        };
        let _ = frame3d.render_to_buffers(context);
        // Submit per view: the camera uniform and the instance buffer are
        // shared, so the next view's writes must not land before this runs.
        buffers.flush(queue);
    });
}

/// Publishes the frame's window camera passes (and, when a pass filters by
/// layer, the batch they filter) to the present system.
///
/// Called after staging so the stored records are the final per-object
/// batch. A frame whose passes all see every layer copies no instance arrays
/// while still keeping `sphere_count` so multi-view passes draw spheres.
pub(super) fn publish_window_frame(
    window_frame: Option<&WindowFrame>,
    passes: &[WindowCamera],
    batch: WindowBatchRef<'_>,
    store: &SmartStore,
) {
    let Some(window_frame) = window_frame else {
        return;
    };
    let mut data = window_frame.0.lock().unwrap_or_else(|e| e.into_inner());
    // Update in place instead of replacing the struct: the fog buffers
    // published later by `publish_fog_context` keep their capacity across
    // frames, and passes reuse theirs too.
    data.passes.clear();
    data.passes.extend_from_slice(passes);
    data.sphere_count = batch.sphere_count;
    data.instances.clear();
    data.entities.clear();
    data.motion.clear();
    data.entity_layers.clear();
    if passes.iter().all(WindowCamera::sees_all) {
        return;
    }
    let layers = store.read_lane::<crate::extraction::RenderLayer>();
    data.entity_layers = batch
        .entities
        .iter()
        .map(|entity| {
            (
                *entity,
                layers
                    .as_ref()
                    .and_then(|lane| lane.get(*entity))
                    .map_or(0, |layer| layer.index()),
            )
        })
        .collect();
    data.instances = batch.instances.to_vec();
    data.entities = batch.entities.to_vec();
    data.motion = batch.motion.to_vec();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_pass(
        viewport: Option<ornis_assets::scene::ViewportRect>,
        layers: u16,
        primary: bool,
    ) -> WindowCamera {
        WindowCamera {
            viewport,
            layers,
            order: 0,
            view_proj: Mat4::IDENTITY,
            eye: Vec3::ZERO,
            entity_index: 0,
            primary,
        }
    }

    /// The single full-window primary camera keeps the unchanged fast path;
    /// any region, layer mask, non-primary camera or extra camera takes the
    /// per-pass loop.
    #[test]
    fn one_full_window_camera_keeps_the_fast_path() {
        let region = ornis_assets::scene::ViewportRect {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        };
        assert!(!needs_multi_view(&[]), "no camera is one view");
        assert!(!needs_multi_view(&[sample_pass(None, u16::MAX, true)]));
        assert!(needs_multi_view(&[sample_pass(
            Some(region),
            u16::MAX,
            true
        )]));
        assert!(needs_multi_view(&[sample_pass(None, 0b1, true)]));
        assert!(
            needs_multi_view(&[sample_pass(None, u16::MAX, false)]),
            "a single surviving non-primary camera must use its authored view"
        );
        assert!(
            needs_multi_view(&[
                sample_pass(None, u16::MAX, true),
                sample_pass(None, u16::MAX, false),
            ]),
            "two cameras are two views even when both fill the window"
        );
    }

    /// Split-screen cameras that all see every layer skip copying instance
    /// records but must still preserve `sphere_count` so spheres draw.
    #[test]
    fn publish_window_frame_keeps_sphere_count_when_all_passes_see_all_layers() {
        let frame = WindowFrame::default();
        let store = SmartStore::new();
        let passes = vec![
            sample_pass(None, u16::MAX, true),
            sample_pass(None, u16::MAX, false),
        ];
        publish_window_frame(
            Some(&frame),
            &passes,
            WindowBatchRef {
                instances: &[],
                entities: &[],
                motion: &[],
                sphere_count: 5,
            },
            &store,
        );
        let data = frame.0.lock().unwrap();
        assert_eq!(data.sphere_count, 5);
        assert!(data.instances.is_empty(), "unfiltered passes copy nothing");
    }

    /// A pass with a layer mask records per-entity layers and copies the batch.
    #[test]
    fn publish_window_frame_copies_batch_when_a_pass_filters_layers() {
        let frame = WindowFrame::default();
        let mut store = SmartStore::new();
        let entity = store.create_entity();
        store.insert(entity, crate::extraction::RenderLayer::new(2).unwrap());
        let passes = vec![sample_pass(None, 0b100, true)];
        let instance = InstanceData {
            model_matrix: Mat4::IDENTITY,
            normal_matrix: Mat4::IDENTITY,
            material_index: crate::renderer::MaterialIdx::from_raw(0),
        };
        publish_window_frame(
            Some(&frame),
            &passes,
            WindowBatchRef {
                instances: &[instance],
                entities: &[entity],
                motion: &[MotionValidity::Valid],
                sphere_count: 1,
            },
            &store,
        );
        let data = frame.0.lock().unwrap();
        assert_eq!(data.sphere_count, 1);
        assert_eq!(data.instances.len(), 1);
        assert_eq!(data.entity_layers.get(&entity), Some(&2));
    }
}
