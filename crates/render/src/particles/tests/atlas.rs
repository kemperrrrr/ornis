//! Packed sprite-atlas GPU parity tests (`GpuTexturedMaterials` + `MaterialImages`).

use glam::Quat;
use glam::Vec3;
use glam::Vec4;
use ornis_core::Entity;
use ornis_gpu_abi::particles as abi;
use ornis_render_particles::gpu::ParticleCamera;

use crate::particles::EmitterInstance;
use crate::particles::ParticleBlend;
use crate::particles::ParticleEmitter;
use crate::particles::ParticleSettings;
use crate::particles::ParticleState;
use crate::particles::ParticleStyle;
use crate::particles::SubEmitter;
use crate::particles::SubEmitterEvent;

use super::{
    SPRITE_CLEAR, SPRITE_WHITE, TestGpu, TestTargets, camera_uniform, clear_depth, clear_target,
    depth_texture, particle_camera, read_target, screen_cover, submit_frame, target_alpha,
    target_lane, target_texture,
};

/// 4×4 base-colour image with two clean columns per half, so the linear
/// sampler never blends across the middle at the readback probe points.
fn half_sprite_image(
    left: [u8; 4],
    right: [u8; 4],
) -> ornis_assets::material_images::MaterialImages {
    use ornis_texture::{CpuImage, TextureImage};
    let mut pixels = Vec::new();
    for _ in 0..4 {
        pixels.extend_from_slice(&left);
        pixels.extend_from_slice(&left);
        pixels.extend_from_slice(&right);
        pixels.extend_from_slice(&right);
    }
    ornis_assets::material_images::MaterialImages {
        base_color: Some(TextureImage::Rgba8(
            CpuImage::from_rgba8(4, 4, pixels).expect("4x4 image"),
        )),
        ..Default::default()
    }
}

/// One static particle from a covering billboard placed at `origin`.
fn sprite_emitter(
    entity: u32,
    texture: Option<crate::renderer::MaterialIdx>,
    sub_emitter: Option<SubEmitter>,
    origin: Vec3,
    extent: f32,
) -> EmitterInstance {
    EmitterInstance::placed(
        Entity::new(entity),
        ParticleEmitter {
            spawn_rate: 0.0,
            burst: 1,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [extent, extent],
            color_start: Vec4::ONE,
            color_end: Vec4::ONE,
            blend: ParticleBlend::Alpha,
            style: ParticleStyle::Billboard,
            texture,
            sub_emitter,
            max_particles: 16,
            seed: 5,
            ..Default::default()
        },
        origin,
        Quat::IDENTITY,
    )
}

/// Target, depth and camera shared by the real-atlas frame sequence.
struct AtlasFrameHarness {
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    camera: ParticleCamera,
    settings: ParticleSettings,
}

impl AtlasFrameHarness {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let (target, target_view) = target_texture(device);
        let (_depth, depth_view) = depth_texture(device);
        clear_depth(device, queue, &depth_view, abi::DEPTH_CLEAR);
        Self {
            target,
            target_view,
            depth_view,
            camera: particle_camera(&camera_uniform()),
            settings: ParticleSettings {
                dt: 1.0 / 60.0,
                gravity: Vec3::ZERO,
                ..Default::default()
            },
        }
    }

    /// Clears the target, steps `state` and draws `emitters`, then reads back.
    fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        state: &mut ParticleState,
        emitters: &[EmitterInstance],
    ) -> Vec<u16> {
        clear_target(device, queue, &self.target_view);
        state.update(emitters, self.settings);
        submit_frame(
            TestGpu { device, queue },
            state,
            TestTargets {
                camera: &self.camera,
                depth: &self.depth_view,
                target: &self.target_view,
            },
        );
        read_target(device, queue, &self.target)
    }
}

/// Frame texture (clear/white), two mirrored sprites, a sub-emitter sprite
/// and a later newcomer sprite.
fn real_atlas_images() -> [ornis_assets::material_images::MaterialImages; 5] {
    [
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
        half_sprite_image(SPRITE_WHITE, SPRITE_CLEAR),
        half_sprite_image(SPRITE_WHITE, SPRITE_CLEAR),
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
        half_sprite_image(SPRITE_CLEAR, SPRITE_WHITE),
    ]
}

/// Left and right half-screen emitters with their own sprites; the right one
/// also carries a sub-emitter texture.
fn real_atlas_emitter_pair() -> (EmitterInstance, EmitterInstance) {
    use crate::renderer::MaterialIdx;
    let half = screen_cover() * 0.5;
    let left = sprite_emitter(
        1,
        Some(MaterialIdx::from_raw(1)),
        None,
        Vec3::new(-half, 0.0, 0.0),
        half,
    );
    let sub = SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [half, half],
            blend: ParticleBlend::Alpha,
            texture: Some(MaterialIdx::from_raw(3)),
            seed: 9,
            ..Default::default()
        }),
    };
    let mut right = sprite_emitter(
        2,
        Some(MaterialIdx::from_raw(2)),
        Some(sub),
        Vec3::new(half, 0.0, 0.0),
        half,
    );
    // The parent dies on the first simulation step so its child actually
    // spawns on the `Death` event and renders with the sub-emitter's tile.
    right.emitter.lifetime = [0.02, 0.02];
    (left, right)
}

#[test]
fn gpu_parity_real_atlas_two_emitters_and_emitter_set_change() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::particles::sprite_atlas::ParticleSpriteBindings;
    use crate::renderer::MaterialIdx;

    let images = real_atlas_images();
    let (left, right) = real_atlas_emitter_pair();
    let frame_one = [left, right.clone()];
    let mut first_bindings = ParticleSpriteBindings::default();
    let first = crate::particles::sprite_atlas::build_particle_sprite_atlas_from_images(
        &device,
        &queue,
        &images,
        &frame_one,
        Some(MaterialIdx::from_raw(0)),
        &mut first_bindings,
    )
    .expect("real packing of two emitters and a sub-emitter");
    let slot_left = first.slot_map[&MaterialIdx::from_raw(1)];
    let slot_right = first.slot_map[&MaterialIdx::from_raw(2)];
    let slot_sub = first.slot_map[&MaterialIdx::from_raw(3)];
    assert_ne!(slot_left, slot_right);
    assert_ne!(slot_right, slot_sub);
    let right_tile = first.slots[slot_right as usize];

    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(first);
    let words = harness.draw(&device, &queue, &mut state, &frame_one);
    assert!(
        target_alpha(&words, 8, 32) > 0.1,
        "left emitter samples its own white-left packed tile"
    );
    assert_eq!(
        target_alpha(&words, 24, 32),
        0.0,
        "left tile is clear right"
    );
    assert!(
        target_alpha(&words, 40, 32) > 0.1,
        "right emitter samples its own white-left packed tile in the same frame"
    );
    assert_eq!(
        target_alpha(&words, 56, 32),
        0.0,
        "right tile is clear right"
    );
    // Step two more frames: the short-lived parent's particles die, its
    // `Death` event spawns the child, and the child draws with the
    // sub-emitter's own mirrored sprite (clear left, white right), distinct
    // from the parent's white-left / clear-right tile.
    let _ = harness.draw(&device, &queue, &mut state, &frame_one);
    let words = harness.draw(&device, &queue, &mut state, &frame_one);
    assert_eq!(
        target_alpha(&words, 40, 32),
        0.0,
        "the sub-emitter child's left half is clear"
    );
    assert!(
        target_alpha(&words, 56, 32) > 0.1,
        "the sub-emitter child actually spawned and painted its own white-right tile"
    );

    // Frame two: the left emitter disappears and a newcomer with the opposite
    // sprite takes its place. The live right-emitter particles must keep
    // sampling their pinned tile instead of the newcomer's or frame tile 0.
    let mut newcomer = sprite_emitter(
        3,
        Some(MaterialIdx::from_raw(4)),
        None,
        Vec3::new(-screen_cover() * 0.5, 0.0, 0.0),
        screen_cover() * 0.5,
    );
    // Only its atlas slot matters: no new particle is spawned so the left half
    // keeps showing the previous emitter's still-live particle.
    newcomer.emitter.burst = 0;
    let frame_two = [newcomer, right];
    let second = crate::particles::sprite_atlas::build_particle_sprite_atlas_from_images(
        &device,
        &queue,
        &images,
        &frame_two,
        Some(MaterialIdx::from_raw(0)),
        &mut first_bindings,
    )
    .expect("packs pinned slots plus the newcomer");
    assert_eq!(second.slot_map[&MaterialIdx::from_raw(2)], slot_right);
    assert_eq!(second.slot_map[&MaterialIdx::from_raw(3)], slot_sub);
    assert_eq!(second.slots[slot_right as usize], right_tile);
    assert_eq!(
        second.slot_map[&MaterialIdx::from_raw(4)],
        4,
        "the newcomer gets a fresh slot instead of reusing a pinned one"
    );
    state.atlas = Some(second);
    let words = harness.draw(&device, &queue, &mut state, &frame_two);
    assert!(
        target_alpha(&words, 8, 32) > 0.1,
        "the removed emitter's live particle still samples its pinned tile"
    );
    assert_eq!(
        target_alpha(&words, 24, 32),
        0.0,
        "pinned left tile is clear right"
    );
}

/// Two emitters with distinct real formats in one frame: a BC1-compressed
/// sprite and a plain RGBA8 sprite, with an `Rgba16Float` frame texture in
/// slot 0. Exercises the blit path desktop hosts need when base colours are
/// compressed.
#[test]
fn gpu_parity_real_atlas_compressed_and_float_textures() {
    let Ok((device, queue)) =
        crate::gpu_test::device(wgpu::Features::TEXTURE_COMPRESSION_BC, false)
    else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (gpu_parity_real_atlas_compressed_and_float_textures)");
        return;
    };
    use crate::gpu_resources::GpuTexturedMaterials;
    use crate::gpu_resources::textured_tests::{insert_raw_material, upload_sprite_materials};
    use crate::particles::sprite_atlas::{ParticleSpriteBindings, build_particle_sprite_atlas};
    use crate::renderer::MaterialIdx;

    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[[255, 255, 255, 255], [0, 255, 0, 255]],
    );
    // f16 white render target for slot 0.
    insert_raw_material(
        &device,
        &queue,
        &textured,
        0,
        0xBC00_0001,
        wgpu::TextureFormat::Rgba16Float,
        (1, 1),
        &[0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C, 0x00, 0x3C],
    );
    // BC1 solid-red 4x4 block for the left emitter.
    insert_raw_material(
        &device,
        &queue,
        &textured,
        2,
        0xBC00_0002,
        wgpu::TextureFormat::Bc1RgbaUnormSrgb,
        (4, 4),
        &[0x00, 0xF8, 0x00, 0xF8, 0x00, 0x00, 0x00, 0x00],
    );
    let half = screen_cover() * 0.5;
    let emitters = [
        sprite_emitter(
            1,
            Some(MaterialIdx::from_raw(2)),
            None,
            Vec3::new(-half, 0.0, 0.0),
            half,
        ),
        sprite_emitter(
            2,
            Some(MaterialIdx::from_raw(1)),
            None,
            Vec3::new(half, 0.0, 0.0),
            half,
        ),
    ];
    let mut bindings = ParticleSpriteBindings::default();
    let atlas = build_particle_sprite_atlas(
        &device,
        &queue,
        &emitters,
        Some(MaterialIdx::from_raw(0)),
        Some(&textured),
        &mut bindings,
        None,
    )
    .expect("blits the compressed and RGBA8 emitters");
    assert_eq!(bindings.slots().len(), 2);
    assert_eq!(bindings.slots().get(&MaterialIdx::from_raw(2)), Some(&1));

    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(atlas);
    let words = harness.draw(&device, &queue, &mut state, &emitters);
    assert!(target_alpha(&words, 8, 32) > 0.1, "left half is drawn");
    assert!(
        target_lane(&words, 8, 32, 0) > 0.5 && target_lane(&words, 8, 32, 1) < 0.1,
        "left emitter samples its BC1-compressed red sprite"
    );
    assert!(target_alpha(&words, 40, 32) > 0.1, "right half is drawn");
    assert!(
        target_lane(&words, 40, 32, 1) > 0.5 && target_lane(&words, 40, 32, 0) < 0.1,
        "right emitter samples its RGBA8 green sprite: red={} green={} blue={} alpha={}",
        target_lane(&words, 40, 32, 0),
        target_lane(&words, 40, 32, 1),
        target_lane(&words, 40, 32, 2),
        target_alpha(&words, 40, 32),
    );
}

/// A sub-emitter's own texture is packed and actually painted by its child
/// particles, distinct from both the parent's tile and slot 0 (the frame
/// texture). Uses a dying parent so the `Death` event fires during the frames.
#[test]
fn gpu_parity_sub_emitter_renders_its_own_atlas_tile() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    use crate::gpu_resources::GpuTexturedMaterials;
    use crate::gpu_resources::textured_tests::upload_sprite_materials;
    use crate::particles::sprite_atlas::{ParticleSpriteBindings, build_particle_sprite_atlas};
    use crate::renderer::MaterialIdx;

    // Slot 0 is fully clear, material 1 is white (parent) and material 2 is
    // red (sub-emitter child), so each tile is distinguishable in readback.
    let textured = GpuTexturedMaterials::default();
    upload_sprite_materials(
        &device,
        &queue,
        &textured,
        &[[0, 0, 0, 0], [255, 255, 255, 255], [255, 0, 0, 255]],
    );
    let cover = screen_cover();
    let sub = SubEmitter {
        on: SubEmitterEvent::Death,
        count: 1,
        emitter: Box::new(ParticleEmitter {
            spawn_rate: 0.0,
            lifetime: [10.0, 10.0],
            speed: [0.0, 0.0],
            size: [cover, cover],
            color_start: Vec4::ONE,
            color_end: Vec4::ONE,
            texture: Some(MaterialIdx::from_raw(2)),
            seed: 9,
            ..Default::default()
        }),
    };
    let mut parent = sprite_emitter(
        1,
        Some(MaterialIdx::from_raw(1)),
        Some(sub),
        Vec3::ZERO,
        cover,
    );
    parent.emitter.lifetime = [0.02, 0.02];
    let emitters = [parent];
    let mut bindings = ParticleSpriteBindings::default();
    let atlas = build_particle_sprite_atlas(
        &device,
        &queue,
        &emitters,
        Some(MaterialIdx::from_raw(0)),
        Some(&textured),
        &mut bindings,
        None,
    )
    .expect("packs parent and sub-emitter tiles");
    assert_eq!(bindings.slots().len(), 2);
    assert_eq!(bindings.slots().get(&MaterialIdx::from_raw(1)), Some(&1));
    let harness = AtlasFrameHarness::new(&device, &queue);
    let mut state = ParticleState::default();
    state.atlas = Some(atlas);
    // Frame 1 spawns the short-lived parent; frame 2 kills it and spawns the
    // child; frame 3 draws only the child with its own colour and tile.
    for _ in 0..3 {
        let _ = harness.draw(&device, &queue, &mut state, &emitters);
    }
    let words = harness.draw(&device, &queue, &mut state, &emitters);
    assert!(
        target_lane(&words, 32, 32, 0) > 0.5
            && target_lane(&words, 32, 32, 1) < 0.1
            && target_lane(&words, 32, 32, 2) < 0.1,
        "the sub-emitter child paints its own red atlas tile, not the parent's white or slot 0"
    );
}
