//! `Renderer3D` entry points for the GPU particle pass.

use crate::mesh::Mesh;
use crate::particles::EmitterInstance;
use crate::particles::ParticleColliderStats;
use crate::particles::ParticleColliders;
use crate::particles::ParticleForces;
use crate::particles::ParticleLayer;
use crate::particles::ParticleSpriteAtlas;
use crate::particles::gpu::ParticleCamera;
use crate::renderer::Renderer3D;
use crate::renderer::read_lock;
use crate::renderer::write_lock;

impl Renderer3D {
    /// Replaces the frame's particle emitters and advances their spawn
    /// accounting by the renderer's measured frame delta
    /// ([`Renderer3D::set_frame_time`]).
    ///
    /// `forces` applies to all emitters. To give different effects their own
    /// forces, use [`Self::set_particle_groups`]. Call once per frame, after
    /// [`Renderer3D::set_camera`] (the pass reads the camera uniform for
    /// billboarding and depth sorting). An empty list disables the pass for
    /// the frame, which then records nothing.
    pub fn set_particles(&self, emitters: &[EmitterInstance], forces: ParticleForces) {
        self.set_particle_groups(&[(emitters.to_vec(), forces)]);
    }

    /// Replaces the frame's particle emitters with one simulation group per
    /// distinct force set, advancing their spawn accounting by the renderer's
    /// measured frame delta ([`Renderer3D::set_frame_time`]).
    ///
    /// Emitters in the same group share one simulation list and one force
    /// uniform; an empty group list disables the pass for the frame.
    pub fn set_particle_groups(&self, groups: &[(Vec<EmitterInstance>, ParticleForces)]) {
        let dt = self.frame_dt_seconds();
        write_lock(&self.particle_state).update(groups, dt);
    }

    /// Replaces the analytic physics colliders the particle simulation tests.
    ///
    /// The set is bounded ([`MAX_COLLIDERS`](ornis_gpu_abi::particles::MAX_COLLIDERS)):
    /// the kernel walks at most that many per particle and the host uploads at
    /// most `MAX_COLLIDERS · COLLIDER_WORDS · 4` bytes per frame. An empty set
    /// (the default) disables the physics collision path without touching the
    /// depth collision. Unlike the depth path, the test is world-space: a
    /// collider outside the camera still counts.
    pub fn set_particle_colliders(&self, colliders: &ParticleColliders) {
        write_lock(&self.particle_state).set_colliders(colliders.clone());
    }

    /// Bounded collider work of the last recorded particle frame: colliders
    /// uploaded, budget drops, uploaded bytes and the worst-case query count
    /// (`list capacity · colliders`). The exact GPU query count is the
    /// [`QUERY_COUNTER`](ornis_gpu_abi::particles::QUERY_COUNTER) word of the
    /// counter buffer.
    pub fn particle_collider_stats(&self) -> ParticleColliderStats {
        read_lock(&self.particle_state).collider_stats()
    }

    /// Sets the base-colour texture the particle sprites sample.
    ///
    /// `None` unbinds it: the draw binds a white 1x1 fallback and a linear
    /// clamp sampler, which leaves the plain radial disc bit-identical. The
    /// ECS path resolves it from [`ParticleTexture`](super::ParticleTexture)
    /// in `RenderSubmit`.
    pub fn set_particle_texture(
        &self,
        texture: Option<wgpu::TextureView>,
        sampler: Option<wgpu::Sampler>,
    ) {
        write_lock(&self.particle_state).set_texture(texture, sampler);
    }

    /// Sets the frame's packed sprite atlas for emitters with distinct
    /// [`ParticleEmitter::texture`](super::ParticleEmitter::texture) values.
    ///
    /// `None` restores the single [`Self::set_particle_texture`] path. The
    /// ECS submit builds the atlas from the frame's material table and calls
    /// this once per frame; hosts without a material table leave it unset.
    pub fn set_particle_sprite_atlas(&self, atlas: Option<ParticleSpriteAtlas>) {
        write_lock(&self.particle_state).set_atlas(atlas);
    }

    /// Slot map currently installed in the renderer, for submit tests.
    #[cfg(test)]
    pub(crate) fn particle_sprite_atlas_slot_map(
        &self,
    ) -> Option<std::collections::HashMap<crate::renderer::MaterialIdx, u32>> {
        read_lock(&self.particle_state).sprite_atlas_slot_map()
    }

    /// Records one frame of the particle pass into `encoder` for the
    /// criterion bench: the same record path the frame plan runs, without
    /// the rest of the frame.
    ///
    /// `#[doc(hidden)]`: public only so the bench (a separate crate root
    /// that never compiles this library under `cfg(test)`) can time it,
    /// exactly like [`try_headless_device`](crate::try_headless_device).
    /// Not a stable API.
    // qual:allow(srp, max_parameters=6) reason: "one argument per frame input: device, queue, encoder, depth, target and the shared mesh"
    #[cfg(feature = "test-util")]
    #[doc(hidden)]
    pub fn record_particles_for_bench(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
        mesh: &Mesh,
    ) {
        self.render_particles(device, queue, encoder, depth, target, mesh);
    }

    /// Records the particle simulation and its indirect billboard/mesh draws
    /// into the deferred HDR layer.
    ///
    /// `mesh` is the frame's shared mesh: a mesh-style emitter instances it
    /// once per particle.
    ///
    /// At most four recordings of one generation before a submit keep their
    /// own parameter blocks; a fifth reuses the oldest (the decal upload
    /// ring's contract).
    // qual:allow(srp, max_parameters=6) reason: "one argument per frame input: device, queue, encoder, depth, target and the shared mesh"
    pub(crate) fn render_particles(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
        mesh: &Mesh,
    ) {
        self.render_particles_into(
            device,
            queue,
            encoder,
            depth,
            target,
            ParticleLayer::Deferred,
            mesh,
        );
    }

    /// Records the particle simulation and its indirect billboard/mesh draws
    /// into the forward HDR layer.
    ///
    /// At 4x the forward layer is multisampled; its resolve view is the
    /// single-sample target this pass draws into (the composite samples it
    /// too), so the draw pipeline stays at one sample.
    // qual:allow(srp, max_parameters=6) reason: "one argument per frame input: device, queue, encoder, depth, forward target and the shared mesh"
    pub(crate) fn render_particles_forward(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        hdr_fwd: &wgpu::TextureView,
        mesh: &Mesh,
    ) {
        let target = if self.sample_count() > 1 {
            self.forward_resolve_view().unwrap_or(hdr_fwd)
        } else {
            hdr_fwd
        };
        self.render_particles_into(
            device,
            queue,
            encoder,
            depth,
            target,
            ParticleLayer::Forward,
            mesh,
        );
    }

    /// Shared body of the two particle draw entry points.
    // qual:allow(srp, max_parameters=7) reason: "the frame inputs: device, queue, encoder, depth, target, layer and the shared mesh"
    #[allow(clippy::too_many_arguments)]
    fn render_particles_into(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        target: &wgpu::TextureView,
        layer: ParticleLayer,
        mesh: &Mesh,
    ) {
        let camera = {
            let uniform = read_lock(&self.camera_cpu);
            let mut camera = ParticleCamera::from_matrices(
                uniform.view_proj,
                uniform.inv_view_proj,
                uniform.camera_pos,
            );
            if self.camera_relative() {
                camera.view_origin = self.world_camera_eye().as_vec3();
            }
            camera
        };
        let sample_count = self.sample_count();
        let mut state = write_lock(&self.particle_state);
        state.record(
            device,
            queue,
            encoder,
            &camera,
            depth,
            target,
            sample_count,
            layer,
            Some(mesh.as_slice()),
        );
    }
}
