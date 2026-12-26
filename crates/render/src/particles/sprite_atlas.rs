//! Packing per-emitter sprite textures into one frame atlas.
//!
//! Distinct [`ParticleEmitter::texture`](super::ParticleEmitter::texture) maps
//! are blitted into a single bound `Rgba8UnormSrgb` texture so particle draw
//! order and alpha sorting stay unchanged. A blit render pass — rather than
//! `copy_texture_to_texture` — handles compressed base colours (BC7, ASTC,
//! ETC2), float render targets and linear/sRGB conversion, and builds one mip
//! chain per tile without bleeding across neighbouring tiles.
// qual:allow(srp, file_length=494) reason: "one sprite atlas module: session bindings, the blit pipeline, tile packing and host/unit tests"
// qual:allow(srp, max_independent_clusters=4) reason: "the bindings, blit pipeline, atlas creation and tile collection are the four phases of one atlas pack"
//!
//! Material-to-slot bindings live in [`ParticleSpriteBindings`] outside the
//! per-frame atlas so a frame that skips packing never resets the slots of
//! live particles. Slots are recycled once their material has been absent for
//! longer than the particle lifetime grace window.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{ParticleSpriteAtlas, SpriteTile};
use crate::gpu_resources::GpuTexturedMaterials;
use crate::renderer::MaterialIdx;

/// Mip-0 source texture, logical size and the material's own sampler.
#[derive(Clone)]
pub(crate) struct SpriteSource {
    pub(crate) texture: wgpu::Texture,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) sampler: wgpu::Sampler,
}

/// Session-wide material-to-slot bindings and cached blit pipeline.
///
/// Kept as an ECS resource alongside `GpuFrameState`: unlike the per-frame
/// atlas, it survives frames that do not pack an atlas and releases slots
/// after their particles can no longer be alive.
#[derive(Default)]
pub struct ParticleSpriteBindings {
    slots: HashMap<MaterialIdx, u32>,
    last_seen: HashMap<MaterialIdx, f32>,
    sim_time: f32,
    blit: Option<ParticleSpriteBlit>,
}

impl ParticleSpriteBindings {
    /// Material-to-slot bindings of this session (slot `0` is the frame
    /// texture and is never named here).
    pub fn slots(&self) -> &HashMap<MaterialIdx, u32> {
        &self.slots
    }

    /// Advances simulation time and releases slots of materials absent for
    /// longer than `grace` seconds, so a long session can reuse slots after
    /// more than 15 textures.
    pub fn begin_frame(&mut self, dt: f32, grace: f32) {
        self.sim_time += dt.max(0.0);
        let now = self.sim_time;
        self.slots.retain(|material, _| {
            let keep = now - self.last_seen.get(material).copied().unwrap_or(now) < grace;
            if !keep {
                self.last_seen.remove(material);
            }
            keep
        });
    }

    /// Marks every material currently used by an emitter as active.
    fn refresh(&mut self, custom: &[MaterialIdx]) {
        for index in custom {
            self.last_seen.insert(*index, self.sim_time);
        }
    }

    /// Assigns the lowest free slot `1..MAX_PARTICLE_SPRITE_TEXTURES` to each
    /// new material, keeping existing pinned slots in place. Unresolved
    /// materials keep their slot and fall back to tile `0` until their image
    /// appears, so a material never switches texture mid-life.
    fn assign_slots(&mut self, custom: &[MaterialIdx]) {
        use super::MAX_PARTICLE_SPRITE_TEXTURES;
        for index in custom {
            if self.slots.contains_key(index) {
                continue;
            }
            let free = (1..MAX_PARTICLE_SPRITE_TEXTURES)
                .find(|slot| !self.slots.values().any(|u| u == slot));
            if let Some(slot) = free {
                self.slots.insert(*index, slot);
            } else {
                warn_once(
                    &WARNED_OVERFLOW,
                    "more than 15 distinct emitter sprite textures; extra textures use the frame texture",
                );
            }
        }
    }

    fn blit_pipeline(&mut self, device: &wgpu::Device) -> &ParticleSpriteBlit {
        self.blit
            .get_or_insert_with(|| ParticleSpriteBlit::new(device))
    }

    /// Refreshes active materials, assigns new slots and ensures the blit
    /// pipeline exists for this frame's atlas build.
    fn prepare(&mut self, device: &wgpu::Device, custom: &[MaterialIdx]) {
        self.refresh(custom);
        self.assign_slots(custom);
        let _ = self.blit_pipeline(device);
    }
}

/// Longest particle lifetime that can still hold a released slot, plus a
/// safety margin; capped to bound slot retention in long-lived sessions.
const SLOT_RELEASE_GRACE: f32 = 120.0;

/// Frame grace window covering the longest lifetime in `emitters`.
pub(crate) fn slot_grace(emitters: &[crate::particles::EmitterInstance]) -> f32 {
    let lifetimes = emitters.iter().flat_map(|instance| {
        let parent = instance.emitter.lifetime[1];
        let sub = instance
            .emitter
            .sub_emitter
            .as_ref()
            .map(|sub| sub.emitter.lifetime[1]);
        [parent].into_iter().chain(sub)
    });
    let longest = lifetimes.fold(0.0_f32, f32::max);
    (longest + 2.0).clamp(2.0, SLOT_RELEASE_GRACE)
}

/// Base-colour GPU texture, logical size and material sampler a material
/// names, or `None` when its image is absent.
pub(crate) fn resolve_source(
    index: Option<MaterialIdx>,
    textured: Option<&GpuTexturedMaterials>,
) -> Option<SpriteSource> {
    let index = index?;
    let textured = textured?;
    let state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
    let set = state.table.get(index.index()).copied().flatten()?;
    let handle = set.binding(crate::textures::TextureRole::BaseColor)?;
    let map = state.cache.textures().get(handle)?;
    Some(SpriteSource {
        texture: map.texture.clone(),
        width: map.width,
        height: map.height,
        sampler: map.sampler.clone(),
    })
}

fn warn_once(flag: &AtomicBool, message: &str) {
    if !flag.swap(true, Ordering::Relaxed) {
        eprintln!("ornis: particle sprite atlas: {message}");
    }
}

static WARNED_OVERFLOW: AtomicBool = AtomicBool::new(false);
static WARNED_TILE_LIMIT: AtomicBool = AtomicBool::new(false);

/// WGSL fullscreen-triangle blit sampling one source at an explicit mip level.
const BLIT_WGSL: &str = r#"
struct Mip { level: vec4f };
@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> mip: Mip;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    var out: VsOut;
    out.pos = vec4f(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2f(x, y);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    return textureSampleLevel(src_tex, src_sampler, in.uv, mip.level.x);
}
"#;

/// Cached blit pipeline shared by every atlas build of one device.
struct ParticleSpriteBlit {
    pipeline: wgpu::RenderPipeline,
    bind_layout: wgpu::BindGroupLayout,
}

impl ParticleSpriteBlit {
    fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        }
    }

    fn new(device: &wgpu::Device) -> Self {
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("particle sprite atlas blit bindings"),
            entries: &[
                Self::entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                Self::entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                Self::entry(
                    2,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: std::num::NonZeroU64::new(MIP_SLOT_BYTES),
                    },
                ),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particle sprite atlas blit layout"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("particle sprite atlas blit"),
            source: wgpu::ShaderSource::Wgsl(BLIT_WGSL.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("particle sprite atlas blit"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            bind_layout,
        }
    }
}

/// Dynamic uniform offset stride (`min_uniform_buffer_offset_alignment`).
const MIP_UNIFORM_STRIDE: u32 = 256;
/// Bytes of one `vec4f` uniform slot carrying the mip level.
const MIP_SLOT_BYTES: u64 = 16;
/// Floats per 32-bit uniform word.
const FLOATS_PER_WORD: u32 = 4;
/// Vertex count of the fullscreen blit triangle.
const BLIT_VERTICES: u32 = 3;

/// Atlas texture, full view, sampler, per-mip uniform and pack encoder.
struct SpriteAtlasPack {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    mip_count: u32,
    mip_uniform: wgpu::Buffer,
    encoder: wgpu::CommandEncoder,
}

/// Allocates a white-cleared mip-chained `Rgba8UnormSrgb` atlas.
fn create_sprite_atlas(device: &wgpu::Device, tile_size: u32, grid: u32) -> SpriteAtlasPack {
    let mip_count = tile_size.trailing_zeros() + 1;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("particle sprite atlas"),
        size: wgpu::Extent3d {
            width: tile_size * grid,
            height: tile_size * grid,
            depth_or_array_layers: 1,
        },
        mip_level_count: mip_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("particle sprite atlas sampler"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        address_mode_w: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        lod_min_clamp: 0.0,
        lod_max_clamp: mip_count as f32,
        compare: None,
        anisotropy_clamp: 1,
        border_color: None,
    });
    let mip_uniform = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle sprite atlas blit mip levels"),
        size: u64::from(mip_count) * u64::from(MIP_UNIFORM_STRIDE),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("particle sprite atlas pack"),
    });
    SpriteAtlasPack {
        texture,
        view,
        sampler,
        mip_count,
        mip_uniform,
        encoder,
    }
}

/// Blits every source into its assigned tile at every mip level.
fn blit_sprite_tiles(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pack: &mut SpriteAtlasPack,
    sources: &[Option<SpriteSource>],
    tile_size: u32,
    grid: u32,
    blit: &ParticleSpriteBlit,
) {
    let mip_words = (MIP_UNIFORM_STRIDE / FLOATS_PER_WORD) as usize;
    let mut mip_data = vec![0.0_f32; mip_words * pack.mip_count as usize];
    for level in 0..pack.mip_count {
        mip_data[level as usize * mip_words] = level as f32;
    }
    queue.write_buffer(&pack.mip_uniform, 0, bytemuck::cast_slice(&mip_data));
    for mip in 0..pack.mip_count {
        let mip_view = pack.texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("particle sprite atlas mip"),
            base_mip_level: mip,
            mip_level_count: Some(1),
            ..Default::default()
        });
        let mut pass = pack.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("particle sprite atlas blit"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &mip_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&blit.pipeline);
        for (slot, source) in sources.iter().enumerate() {
            let Some(source) = source else {
                continue;
            };
            let source_view = source
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("particle sprite atlas blit source"),
                layout: &blit.bind_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&source_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&source.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &pack.mip_uniform,
                            offset: 0,
                            size: std::num::NonZeroU64::new(MIP_SLOT_BYTES),
                        }),
                    },
                ],
            });
            let scale = 1_u32 << mip;
            let mip_tile = (tile_size / scale).max(1);
            let column = slot as u32 % grid;
            let row = slot as u32 / grid;
            let x = column * mip_tile;
            let y = row * mip_tile;
            let width = (source.width.min(tile_size) / scale).max(1).min(mip_tile);
            let height = (source.height.min(tile_size) / scale).max(1).min(mip_tile);
            pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, y, width, height);
            pass.set_bind_group(0, &group, &[mip * MIP_UNIFORM_STRIDE]);
            pass.draw(0..BLIT_VERTICES, 0..1);
        }
    }
}

/// Adds one unpinned, not-yet-collected sprite material to `custom`.
fn collect_sprite_material(
    custom: &mut Vec<MaterialIdx>,
    bindings: &ParticleSpriteBindings,
    index: Option<MaterialIdx>,
) {
    if let Some(index) = index
        && !bindings.slots().contains_key(&index)
        && !custom.contains(&index)
    {
        custom.push(index);
    }
}

/// Distinct sprite materials of enabled emitters and all sub-emitters, in
/// first appearance order; pinned materials keep their existing slot.
///
/// Sub-emitters are visited even when their parent is disabled this frame:
/// children spawned earlier can still be alive and reference the child's
/// slot. Paused parents' own materials stay covered by their pinned slots.
fn custom_sprite_materials(
    emitters: &[crate::particles::EmitterInstance],
    bindings: &ParticleSpriteBindings,
) -> Vec<MaterialIdx> {
    let mut custom = Vec::new();
    for instance in emitters {
        if instance.emitter.enabled {
            collect_sprite_material(&mut custom, bindings, instance.emitter.texture);
        }
        if let Some(sub) = &instance.emitter.sub_emitter {
            collect_sprite_material(&mut custom, bindings, sub.emitter.texture);
        }
    }
    custom
}

/// Sources of all slots: slot `0` is the frame texture, slots `1..` are the
/// materials pinned in `bindings` (including textures of paused emitters).
fn sprite_sources(
    bindings: &ParticleSpriteBindings,
    frame_texture: Option<MaterialIdx>,
    textured: Option<&GpuTexturedMaterials>,
) -> Vec<Option<SpriteSource>> {
    let last_slot = bindings.slots().values().copied().max().unwrap_or(0) as usize;
    let mut by_slot = vec![None; last_slot + 1];
    by_slot[0] = resolve_source(frame_texture, textured);
    for (index, slot) in bindings.slots() {
        if *slot == 0 || *slot as usize >= by_slot.len() {
            continue;
        }
        by_slot[*slot as usize] = resolve_source(Some(*index), textured);
    }
    by_slot
}

/// Power-of-two tile edge covering the largest source, capped at 512 px.
fn sprite_tile_size(sources: &[Option<SpriteSource>]) -> u32 {
    const MAX_TILE: u32 = 512;
    let largest = sources
        .iter()
        .flatten()
        .map(|source| source.width.max(source.height))
        .max()
        .unwrap_or(1);
    if largest > MAX_TILE {
        warn_once(
            &WARNED_TILE_LIMIT,
            "sprite textures above 512 px are scaled down into the 512x512 tile",
        );
    }
    largest.clamp(1, MAX_TILE).next_power_of_two()
}

/// UV rectangle of every atlas slot, starting with slot `0` (the frame
/// texture or white fallback). Unoccupied slots point at slot `0`.
fn sprite_atlas_tiles(
    sources: &[Option<SpriteSource>],
    tile_size: u32,
    grid: u32,
) -> Vec<SpriteTile> {
    use super::sprite_tile;
    let fallback_tile = match sources.first() {
        Some(Some(source)) => sprite_tile(
            0,
            0,
            source.width.min(tile_size),
            source.height.min(tile_size),
            tile_size,
        ),
        _ => sprite_tile(0, 0, 1, 1, tile_size),
    };
    let mut slots = vec![fallback_tile; super::MAX_PARTICLE_SPRITE_TEXTURES as usize];
    for (slot, source) in sources.iter().enumerate().skip(1) {
        if slot >= slots.len() {
            break;
        }
        let Some(source) = source else {
            continue;
        };
        slots[slot] = sprite_tile(
            slot as u32 % grid,
            slot as u32 / grid,
            source.width.min(tile_size),
            source.height.min(tile_size),
            tile_size,
        );
    }
    slots
}

/// Packs the frame's distinct per-emitter sprite textures into one atlas.
///
/// Slot `0` carries the frame-level `ParticleTexture` (or a white fallback);
/// slots `1..` carry the distinct `ParticleEmitter::texture` maps, including
/// sub-emitters (even under a paused parent, while its children live).
/// `bindings` owns the stable material-to-slot map across frames, so live
/// particles never change the texture they sample even if a frame skips
/// packing. Without any custom texture this returns `None`, keeping the
/// legacy single-texture path bit-identical.
/// `buffers` collects the blit command buffer into the frame's single flush
/// submit; `None` submits it immediately (host-side and test callers).
// qual:allow(srp, max_parameters=7) reason: "the device, queue, emitters, frame texture, textured materials, session bindings and frame command buffers are one atlas build's whole input"
pub(crate) fn build_particle_sprite_atlas(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    emitters: &[crate::particles::EmitterInstance],
    frame_texture: Option<MaterialIdx>,
    textured: Option<&GpuTexturedMaterials>,
    bindings: &mut ParticleSpriteBindings,
    buffers: Option<&crate::gpu_resources::FrameCommandBuffers>,
) -> Option<ParticleSpriteAtlas> {
    use super::SPRITE_ATLAS_GRID;
    let custom = custom_sprite_materials(emitters, bindings);
    bindings.prepare(device, &custom);
    if bindings.slots().is_empty() {
        return None;
    }
    let sources = sprite_sources(bindings, frame_texture, textured);
    let tile_size = sprite_tile_size(&sources);
    let mut pack = create_sprite_atlas(device, tile_size, SPRITE_ATLAS_GRID);
    let blit = bindings.blit_pipeline(device);
    blit_sprite_tiles(
        device,
        queue,
        &mut pack,
        &sources,
        tile_size,
        SPRITE_ATLAS_GRID,
        blit,
    );
    let command = pack.encoder.finish();
    match buffers {
        Some(buffers) => buffers
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(command),
        None => {
            let _ = queue.submit([command]);
        }
    }
    let slots = sprite_atlas_tiles(&sources, tile_size, SPRITE_ATLAS_GRID);
    Some(ParticleSpriteAtlas {
        view: pack.view,
        sampler: pack.sampler,
        slots,
        slot_map: bindings.slots().clone(),
    })
}

/// Test-only bridge from material images to the real packing path.
// qual:allow(srp, max_parameters=6) reason: "test bridge: the device, queue, material images, emitters, frame texture and session bindings mirror the real packer"
#[cfg(test)]
pub(crate) fn build_particle_sprite_atlas_from_images(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    images: &[ornis_assets::material_images::MaterialImages],
    emitters: &[crate::particles::EmitterInstance],
    frame_texture: Option<MaterialIdx>,
    bindings: &mut ParticleSpriteBindings,
) -> Option<ParticleSpriteAtlas> {
    use crate::render_targets::CameraTextureBindings;
    let textured = GpuTexturedMaterials::default();
    {
        let mut state = textured.0.lock().unwrap_or_else(|e| e.into_inner());
        let images = images.iter().cloned().map(Some).collect::<Vec<_>>();
        let Ok(table) =
            state
                .cache
                .upload_table(device, queue, &images, &CameraTextureBindings::default())
        else {
            return None;
        };
        state.table = table;
    }
    build_particle_sprite_atlas(
        device,
        queue,
        emitters,
        frame_texture,
        Some(&textured),
        bindings,
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::particles::EmitterInstance;
    use crate::renderer::MaterialIdx;
    use glam::Quat;

    fn emitter(index: u32, texture: Option<MaterialIdx>) -> EmitterInstance {
        EmitterInstance::placed(
            ornis_core::Entity::new(index),
            crate::particles::ParticleEmitter {
                texture,
                ..Default::default()
            },
            glam::Vec3::ZERO,
            Quat::IDENTITY,
        )
    }

    #[test]
    fn bindings_expire_only_after_the_grace_window() {
        let mut bindings = ParticleSpriteBindings::default();
        let first = MaterialIdx::from_raw(1);
        let second = MaterialIdx::from_raw(2);
        bindings.begin_frame(0.5, 3.0);
        bindings.refresh(&[first]);
        bindings.assign_slots(&[first]);
        assert_eq!(bindings.slots().get(&first), Some(&1));
        bindings.begin_frame(1.0, 3.0);
        assert!(bindings.slots().contains_key(&first));
        bindings.begin_frame(2.0, 3.0);
        assert!(!bindings.slots().contains_key(&first));
        bindings.refresh(&[second]);
        bindings.assign_slots(&[second]);
        assert_eq!(
            bindings.slots().get(&second),
            Some(&1),
            "released slot is reused by a later material"
        );
    }

    #[test]
    fn slot_grace_covers_the_longest_emitter_lifetime() {
        let emitters = [emitter(1, None)];
        assert_eq!(slot_grace(&emitters), 4.0);
        let mut long = emitter(2, None);
        long.emitter.lifetime = [1.0, 30.0];
        assert_eq!(slot_grace(&[long]), 32.0);
        assert_eq!(slot_grace(&[]), 2.0);
    }
}
