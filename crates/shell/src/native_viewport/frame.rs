//! Scene → GPU frame state for the native viewport.
//!
//! One [`ViewportFrame`] owns everything a frame needs once the surface
//! exists: the replica world (the same [`ReplicaGameWorld`] the browser
//! viewport uses), the renderer, the frame plan and the scene version the GPU
//! data came from. [`ViewportFrame::apply_snapshot`] is the only way a scene
//! enters it, so "the GPU never draws a stale world" is a property of the
//! type rather than of the call order.
//!
//! The frame path is deliberately the *same* one the WASM viewport uses —
//! `ReplicaGameWorld::frame_upload` → `Renderer3D::upload_*` →
//! `RenderFrame3D::render` — so the prototype cannot introduce a rendering
//! difference that the perf budget would have to absorb. The shell is a new
//! *caller* of the render crate, not a new implementation inside it.
//!
//! macOS-only, like the surface it draws into (see the parent module).

use ornis_app::{ReplicaGameWorld, SceneSnapshot, SnapshotEntityMeta};
use ornis_core::InputState;
use ornis_editor::{Hovered, Selected, install_editor};
use ornis_render::{
    AaWiring, AntiAliasMode, Bloom, FrameUpload, OrbitCamera, PointerDpr, RenderContext,
    RenderFrame3D, RenderLights, Renderer3D, Technique, camera_view_projection, read_orbit_camera,
};

mod pool;

use pool::PoolState;

/// Outline flag for a selected instance (the WASM viewport's mapping).
const OUTLINE_SELECTED: u32 = 2;
/// Outline flag for a hovered instance.
const OUTLINE_HOVERED: u32 = 1;
/// Placeholder sphere tessellation before the first snapshot arrives.
const PLACEHOLDER_MESH: (u32, u32) = (8, 6);

/// What the last applied frame holds, for the shell's status line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// Instanced draws uploaded from the current snapshot.
    pub instances: u32,
    /// Scene snapshot version the GPU data came from (`0` = nothing yet).
    pub version: u64,
}

/// Surface description the frame is built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceSpec {
    /// Swap-chain format.
    pub format: wgpu::TextureFormat,
    /// Drawable width, device pixels.
    pub width: u32,
    /// Drawable height, device pixels.
    pub height: u32,
}

/// GPU state of the native viewport.
pub struct ViewportFrame {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    plan: RenderFrame3D,
    world: ReplicaGameWorld,
    mesh: ornis_render::Mesh,
    mesh_params: (u32, u32),
    instance_count: u32,
    /// Transforms of the last applied snapshot: the paged pool's
    /// per-frame residency demand is computed from them (`pool`).
    instances: Vec<ornis_render::InstanceData>,
    /// Host state of the paged meshlet pool, when it armed the sphere
    /// paged (`ORNIS_MESHLET_POOL_BYTES`; payloads stream from
    /// `ORNIS_MESHLET_POOL_FILE` when set, #385).
    pool: Option<PoolState>,
    version: u64,
    size: (u32, u32),
}

impl ViewportFrame {
    /// Builds the frame state for a surface, with an empty replica world.
    ///
    /// Anti-aliasing follows the WASM viewport (FXAA, single-sample): the
    /// shell renders the same picture as the browser for the same scene, which
    /// is what makes "the viewport behaves the same in both places" a
    /// testable claim. Hardware MSAA negotiation stays the native runner's
    /// policy for its own window; the shell does not silently differ.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, spec: SurfaceSpec) -> Self {
        let mut world = ReplicaGameWorld::new_replica();
        install_editor(world.engine_mut());
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: spec.format,
            width: spec.width.max(1),
            height: spec.height.max(1),
            present_mode: ornis_render::surface_present_mode(),
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = Renderer3D::new(&device, &config, ornis_render::SINGLE_SAMPLE_COUNT);
        renderer.set_anti_alias(AntiAliasMode::Fxaa);
        // #337/#233: the same choice as the native runner
        // (`ORNIS_FRAME_CULLING`, auto by default).
        renderer.set_frame_culling(ornis_render::frame_culling_from_env());
        renderer.set_detail_culling(ornis_render::detail_culling_from_env());
        let plan = RenderFrame3D::new_with_aa_outline(
            spec.format,
            (config.width, config.height),
            Technique::Hybrid,
            Bloom::Off,
            AaWiring::new(AntiAliasMode::Fxaa),
        );
        let mut frame = Self {
            mesh: ornis_render::create_sphere(&device, 1.0, PLACEHOLDER_MESH.0, PLACEHOLDER_MESH.1),
            device,
            queue,
            renderer,
            plan,
            world,
            mesh_params: PLACEHOLDER_MESH,
            instance_count: 0,
            instances: Vec::new(),
            pool: None,
            version: 0,
            size: (config.width, config.height),
        };
        frame.arm_meshlet_culling();
        frame
    }

    /// Arms the meshlet culling of the placeholder sphere when
    /// `ORNIS_MESHLET_CULLING` asks for it (#385), as the native runner
    /// arms it; a refused DAG logs and the instances draw as before.
    /// `ORNIS_MESHLET_POOL_BYTES` instead arms the DAG paged (its
    /// indices stream per frame, see `pool`); a refused paged DAG
    /// falls back to the whole upload. Arming the pool builds the
    /// DAG's flat stream once (the stream file is written from and
    /// verified against it); afterwards only resident clusters'
    /// payloads stay in RAM.
    fn arm_meshlet_culling(&mut self) {
        self.pool = None;
        if !ornis_render::meshlet_culling_from_env() {
            return;
        }
        if let Some(budget) = ornis_render::meshlet_pool_from_env() {
            match self.renderer.arm_sphere_paged_meshlet_culling(
                &self.device,
                &self.mesh,
                self.mesh_params.0,
                self.mesh_params.1,
                budget,
            ) {
                Some((dag, flat, ranges)) => {
                    let source = pool::pool_source(flat);
                    self.pool = Some(PoolState::new(dag, ranges, source, budget));
                    return;
                }
                None => {
                    eprintln!("shell viewport: the paged sphere DAG was refused; arming it whole");
                }
            }
        }
        if !self.renderer.arm_sphere_meshlet_culling(
            &self.device,
            &self.mesh,
            1.0,
            self.mesh_params.0,
            self.mesh_params.1,
        ) {
            eprintln!("shell viewport: the sphere DAG was refused; drawing instances");
        }
    }

    /// Resizes the drawable (the layer bounds changed).
    ///
    /// Renderer targets and the plan's `MatchSurface` resources move
    /// together, exactly as the native runner's `Resized` handler does — a
    /// renderer and plan at different sizes is the classic resize flicker.
    pub fn resize(&mut self, width: u32, height: u32) {
        let size = (width.max(1), height.max(1));
        if size == self.size {
            return;
        }
        self.size = size;
        self.renderer.resize(&self.device, size.0, size.1);
        self.plan.set_surface_size(size.0, size.1);
    }

    /// Publishes the pointer scale and resizes the drawable in one step.
    ///
    /// The drawable size is the page's rectangle times the backing scale, so
    /// the two always arrive together: one call keeps them in step and there is
    /// no way to publish a scale for a size the surface does not have. This is
    /// the path [`crate::native_viewport::ViewportHost`] calls after every
    /// placement, so it is exercised on the first bounds post.
    // qual:allow(test_quality, untested) reason: "wgpu-only; the scale sanitising (sanitize_pointer_scale) and the resize decision are pinned by host tests, resizing targets needs a device"
    pub fn resize_scaled(&mut self, width: u32, height: u32, scale: f32) {
        self.world
            .engine_mut()
            .world_mut()
            .resources_mut()
            .insert(PointerDpr(sanitize_pointer_scale(scale)));
        self.resize(width, height);
    }

    /// Applies one `/api/scene` snapshot.
    ///
    /// Returns `false` for a reply older than what is already uploaded: the
    /// viewport polls and streams events on the same channel, so an
    /// out-of-order snapshot must not roll the scene back. The whole world is
    /// replaced (the contract's semantics — the server owns the scene) and the
    /// GPU data is re-uploaded in one pass.
    pub fn apply_snapshot(&mut self, snapshot: &SceneSnapshot) -> bool {
        if snapshot.version <= self.version {
            return false;
        }
        self.world.replace_scene(&snapshot.scene);
        mirror_marks(&mut self.world, &snapshot.meta);
        self.world
            // The active `Camera` component wins over the legacy root camera.
            .spawn(OrbitCamera::from_desc(&snapshot.scene.view_camera()));
        self.world.frame(0.0);

        let upload = self.world.frame_upload();
        let lights = RenderLights::from_scene(&snapshot.scene);
        if upload.mesh_params != self.mesh_params {
            self.mesh = ornis_render::create_sphere(
                &self.device,
                1.0,
                upload.mesh_params.0,
                upload.mesh_params.1,
            );
            self.mesh_params = upload.mesh_params;
            self.arm_meshlet_culling();
        }
        self.renderer
            .upload_materials(&self.device, &self.queue, &upload.materials);
        self.renderer
            .upload_instances(&self.device, &self.queue, &upload.instances);
        // The paged pool's demand reads the transforms (`pool`).
        self.instances = upload.instances.clone();
        // `Color` stores linear RGB; the renderer's ambient argument is that
        // triple (alpha is not part of the lighting uniform).
        let ambient = lights.ambient.to_linear_rgb().as_array();
        self.renderer
            .set_lights(&self.queue, ambient, &lights.set_lights_args());
        self.plan
            .set_outline_flags(&outline_flags(&self.world, &upload));
        self.instance_count = u32::try_from(upload.instances.len()).unwrap_or(u32::MAX);
        self.version = snapshot.version;
        true
    }

    /// Advances the simulation by `delta` seconds and draws one frame into
    /// `target`.
    ///
    /// `delta` is the wall-clock interval since the previous frame; the caller
    /// clamps it (see `clamp_frame_dt`) so a hitch cannot fast-forward the
    /// simulation.
    pub fn render(&mut self, target: &wgpu::TextureView, delta: f32) {
        self.world.frame(delta);
        self.sync_camera();
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("shell viewport encoder"),
            });
        self.plan.render(
            RenderContext {
                device: &self.device,
                queue: &self.queue,
                encoder: &mut encoder,
                target,
            },
            &self.renderer,
            &self.mesh,
            self.instance_count,
        );
        self.queue.submit(std::iter::once(encoder.finish()));
    }

    /// Publishes the orbit camera for the current drawable size and
    /// prepares this frame's shared batch (#385): outside the ECS
    /// present systems the host stages and prepares the armed
    /// indirect batch itself, once the camera is published and the
    /// frame's records are uploaded — without this step an armed
    /// meshlet culling would never reach the draw and the DAG upload
    /// would be wasted work. With the culling off the prepare is the
    /// direct-batch reset the ECS present path runs every frame.
    fn sync_camera(&mut self) {
        let Some(camera) = read_orbit_camera(self.world.engine()) else {
            return;
        };
        let (view_proj, eye) = camera_view_projection(&camera.view_parameters(), self.size);
        self.renderer
            .set_camera(&self.queue, &view_proj.to_cols_array_2d(), eye.to_array());
        // The paged pool streams this frame's demand before the
        // prepare below lets the culling keep clusters (#385).
        self.apply_pool_demand(view_proj, eye);
        self.renderer.prepare_indirect_batch_frame(
            &self.device,
            &self.queue,
            view_proj,
            usize::try_from(self.instance_count).unwrap_or(usize::MAX),
            &self.mesh,
        );
    }

    /// Applies one forwarded viewport input snapshot (see the crate's
    /// `viewport_ipc`): the pressed sets are authoritative for the frame, so a
    /// dropped post cannot leave a key or button stuck.
    pub fn apply_input(&mut self, input: &editor_backend::BrowserInput) {
        let world = self.world.engine_mut().world_mut();
        if world.resources().get::<InputState>().is_none() {
            world.resources_mut().insert(InputState::default());
        }
        let Some(state) = world.resources_mut().get_mut::<InputState>() else {
            return;
        };
        state.apply_snapshot(
            &input.pressed_keys,
            &input.pressed_mouse_buttons,
            input.pointer_position,
            input.pointer_delta,
            input.wheel_delta,
        );
    }

    /// Diagnostics for the shell's status line.
    pub fn stats(&self) -> FrameStats {
        FrameStats {
            instances: self.instance_count,
            version: self.version,
        }
    }

    /// Current drawable size, device pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }
}

/// Outline flag for one instance: selection outranks hover.
fn outline_flag(is_selected: bool, is_hovered: bool) -> u32 {
    match (is_selected, is_hovered) {
        (true, _) => OUTLINE_SELECTED,
        (false, true) => OUTLINE_HOVERED,
        (false, false) => 0,
    }
}

/// A usable pointer scale: non-finite and non-positive ratios mean "unscaled".
fn sanitize_pointer_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Outline flags parallel to `upload.instances`: `2` selected, `1` hovered.
///
/// The WASM viewport's mapping, so selection chrome looks the same in both.
fn outline_flags(world: &ReplicaGameWorld, upload: &FrameUpload) -> Vec<u32> {
    let Some(store) = world.engine().world().store() else {
        return Vec::new();
    };
    let selected = store.read_lane::<Selected>();
    let hovered = store.read_lane::<Hovered>();
    upload
        .instance_entities
        .iter()
        .map(|entity| {
            let is_selected = selected.as_ref().is_some_and(|lane| lane.contains(*entity));
            let is_hovered = hovered.as_ref().is_some_and(|lane| lane.contains(*entity));
            outline_flag(is_selected, is_hovered)
        })
        .collect()
}

/// Mirrors the snapshot's editor marks onto the freshly rebuilt replica.
///
/// `replace_scene` destroys and recreates every scene entity, so marks cannot
/// survive a snapshot on their own. A length mismatch means the payload
/// changed shape between parse and insert: marks are cosmetic, so clearing
/// beats mislabelling the wrong entity.
fn mirror_marks(world: &mut ReplicaGameWorld, meta: &[SnapshotEntityMeta]) {
    let entities = world.entities().to_vec();
    let Some(store) = world.engine_mut().world_mut().store_mut() else {
        return;
    };
    if entities.len() != meta.len() {
        for entity in entities {
            let mut lane = match store.write_lane::<Selected>() {
                Some(lane) => lane,
                None => return,
            };
            lane.remove(entity);
        }
        return;
    }
    for (entity, meta) in entities.into_iter().zip(meta) {
        if meta.editor.selected {
            store.insert(entity, Selected);
        }
        if meta.editor.hovered {
            store.insert(entity, Hovered);
        }
    }
}

#[cfg(test)]
mod tests {
    // GPU-only surface: these assertions run on macOS, where the surface and
    // the Metal device exist (CI is Linux, so the module is compiled out
    // there). They pin the policies this file owns rather than pixels — pixel
    // parity is the render crate's own gate.
    use super::*;

    #[test]
    fn pointer_scale_rejects_degenerate_ratios() {
        // The value only has to be a sane divisor for pointer deltas; a bad
        // ratio must not scale the camera by infinity.
        for bad in [f32::NAN, f32::INFINITY, 0.0, -1.0] {
            assert_eq!(sanitize_pointer_scale(bad), 1.0, "scale {bad}");
        }
        assert_eq!(sanitize_pointer_scale(2.0), 2.0);
    }

    #[test]
    fn outline_flags_follow_selection_then_hover() {
        // Selected wins over hovered: the outline is one flag per instance.
        assert_eq!(outline_flag(true, true), OUTLINE_SELECTED);
        assert_eq!(outline_flag(true, false), OUTLINE_SELECTED);
        assert_eq!(outline_flag(false, true), OUTLINE_HOVERED);
        assert_eq!(outline_flag(false, false), 0);
    }
}
