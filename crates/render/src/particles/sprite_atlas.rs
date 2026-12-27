//! Packing per-emitter sprite textures into one frame atlas.
//!
//! Distinct [`ParticleEmitter::texture`](super::ParticleEmitter::texture) maps
//! are blitted into a single bound `Rgba8UnormSrgb` texture so particle draw
//! order and alpha sorting stay unchanged. A blit render pass — rather than
//! `copy_texture_to_texture` — handles compressed base colours (BC7, ASTC,
//! ETC2), float render targets and linear/sRGB conversion, and builds one mip
//! chain per tile without bleeding across neighbouring tiles. The blit shader
//! comes from `ornis-gpu-particle-atlas` via `xtask build-shaders`; unchanged
//! sources reuse the cached atlas with no new pack command buffer.
// qual:allow(srp, file_length=868) reason: "one sprite atlas module: session bindings, the translated blit pipeline, cached tile packing and host/unit tests"
// qual:allow(srp, max_independent_clusters=3) reason: "the bindings, blit pipeline and atlas creation/collection are three cohesive phases of one atlas pack"
//!
//! Material-to-slot bindings live in [`ParticleSpriteBindings`] outside the
//! per-frame atlas so a frame that skips packing never resets the slots of
//! live particles. Each pinned material keeps its own particle-lifetime grace
//! window, renewed every frame while the material is active, so removing an
//! emitter cannot evict a slot before its existing particles die.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{ParticleSpriteAtlas, SpriteTile};
use crate::gpu_resources::GpuTexturedMaterials;
use crate::renderer::MaterialIdx;

/// Mip-0 source texture, logical size and the material's own sampler.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SpriteSource {
    pub(crate) texture: wgpu::Texture,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) sampler: wgpu::Sampler,
    /// Anisotropy clamp of the material's sampler, carried into the shared
    /// atlas sampler so packing never downgrades filtering.
    pub(crate) anisotropy: u16,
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
    grace: HashMap<MaterialIdx, f32>,
    sim_time: f32,
    blit: Option<ParticleSpriteBlit>,
    atlas: Option<AtlasCache>,
}

impl ParticleSpriteBindings {
    /// Material-to-slot bindings of this session (slot `0` is the frame
    /// texture and is never named here).
    pub fn slots(&self) -> &HashMap<MaterialIdx, u32> {
        &self.slots
    }

    /// Advances simulation time and releases slots whose material has been
    /// absent for longer than *its own* grace window, so a long session can
    /// reuse slots while still protecting long-lived particles.
    pub fn begin_frame(&mut self, dt: f32) {
        self.sim_time += dt.max(0.0);
        let now = self.sim_time;
        self.slots.retain(|material, _| {
            let grace = self
                .grace
                .get(material)
                .copied()
                .unwrap_or(SLOT_RELEASE_GRACE);
            let keep = now - self.last_seen.get(material).copied().unwrap_or(now) < grace;
            if !keep {
                self.last_seen.remove(material);
                self.grace.remove(material);
            }
            keep
        });
    }

    /// Refreshes every active material — including already pinned ones — and
    /// records the longest particle lifetime grace seen for each. A pinned
    /// material's grace never shrinks while it stays pinned, so removing a
    /// long-lived emitter cannot evict its slot before its particles die.
    fn refresh(&mut self, active: &[(MaterialIdx, f32)]) {
        for (index, grace) in active {
            self.last_seen.insert(*index, self.sim_time);
            let stored = self.grace.entry(*index).or_insert(*grace);
            *stored = (*stored).max(*grace);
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
    fn prepare(&mut self, device: &wgpu::Device, active: &[(MaterialIdx, f32)]) {
        let custom = active.iter().map(|(index, _)| *index).collect::<Vec<_>>();
        self.refresh(active);
        self.assign_slots(&custom);
        let _ = self.blit_pipeline(device);
    }
}

/// Longest particle lifetime that can still hold a released slot, plus a
/// safety margin; capped to bound slot retention in long-lived sessions.
const SLOT_RELEASE_GRACE: f32 = 120.0;

/// Grace window covering particles of one lifetime range, plus a margin.
fn life_grace(lifetime: f32) -> f32 {
    (lifetime + 2.0).clamp(2.0, SLOT_RELEASE_GRACE)
}

/// All sprite materials used by this frame's emitters with the grace window
/// their particles require; sub-emitters are visited even under a paused
/// parent, since children spawned earlier can still be alive.
fn active_sprite_materials(
    emitters: &[crate::particles::EmitterInstance],
) -> Vec<(MaterialIdx, f32)> {
    let mut active = Vec::new();
    for instance in emitters {
        let parent_grace = life_grace(instance.emitter.lifetime[1]);
        if instance.emitter.enabled
            && let Some(texture) = instance.emitter.texture
        {
            active.push((texture, parent_grace));
        }
        if let Some(sub) = &instance.emitter.sub_emitter
            && let Some(texture) = sub.emitter.texture
        {
            active.push((
                texture,
                parent_grace.max(life_grace(sub.emitter.lifetime[1])),
            ));
        }
    }
    active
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
        anisotropy: crate::flags::AnisotropyLevel::DEFAULT.get(),
    })
}

fn warn_once(flag: &AtomicBool, message: &str) {
    if !flag.swap(true, Ordering::Relaxed) {
        eprintln!("ornis: particle sprite atlas: {message}");
    }
}

static WARNED_OVERFLOW: AtomicBool = AtomicBool::new(false);
static WARNED_TILE_LIMIT: AtomicBool = AtomicBool::new(false);

/// Generated WGSL of the translated atlas blit (`ornis-gpu-particle-atlas`).
const ATLAS_WGSL: &str = include_str!("../shaders/particle_atlas_generated.wgsl");
/// Vertex count of the fullscreen quad.
const BLIT_VERTICES: u32 = 4;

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
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particle sprite atlas blit layout"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("particle sprite atlas blit"),
            source: wgpu::ShaderSource::Wgsl(ATLAS_WGSL.into()),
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
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                cull_mode: None,
                ..Default::default()
            },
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

/// Reusable atlas texture and cached per-tile bind groups of one session.
///
/// An unchanged source signature skips the blit completely, so steady frames
/// neither recreate the atlas texture/sampler nor submit a new command buffer.
struct AtlasCache {
    tile_size: u32,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    mip_count: u32,
    signature: Vec<Option<SpriteSource>>,
    groups: HashMap<(u32, u32), wgpu::BindGroup>,
}

/// Sampler matching the strongest material sampler of the packed sources.
fn atlas_sampler(device: &wgpu::Device, sources: &[Option<SpriteSource>]) -> wgpu::Sampler {
    let anisotropy = sources
        .iter()
        .flatten()
        .map(|source| source.anisotropy)
        .max()
        .unwrap_or(crate::flags::AnisotropyLevel::OFF.get());
    let mut descriptor =
        crate::flags::SamplerKind::LinearRepeat(crate::flags::AnisotropyLevel::new(anisotropy))
            .descriptor();
    descriptor.label = Some("particle sprite atlas sampler");
    device.create_sampler(&descriptor)
}

/// Creates (or reuses) the white-cleared mip-chained `Rgba8UnormSrgb` atlas.
fn create_sprite_atlas<'a>(
    device: &wgpu::Device,
    cache: &'a mut Option<AtlasCache>,
    tile_size: u32,
    grid: u32,
    sources: &[Option<SpriteSource>],
) -> Option<&'a mut AtlasCache> {
    let mip_count = tile_size.trailing_zeros() + 1;
    let rebuild = !matches!(cache, Some(existing) if existing.tile_size == tile_size && existing.signature == sources);
    if rebuild {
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
                | wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = atlas_sampler(device, sources);
        *cache = Some(AtlasCache {
            tile_size,
            texture,
            view,
            sampler,
            mip_count,
            signature: Vec::new(),
            groups: HashMap::new(),
        });
    }
    cache.as_mut()
}

/// Blits every source into its assigned tile at every mip level, sampling
/// source mip `m` through a single-mip view and clipping to the tile's rect.
///
/// Returns `None` when the cached atlas already holds these exact sources.
fn blit_sprite_tiles(
    device: &wgpu::Device,
    cache: &mut AtlasCache,
    sources: &[Option<SpriteSource>],
    tile_size: u32,
    grid: u32,
    blit: &ParticleSpriteBlit,
) -> Option<wgpu::CommandBuffer> {
    if cache.signature == sources {
        return None;
    }
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("particle sprite atlas pack"),
    });
    for mip in 0..cache.mip_count {
        let mip_view = cache.texture.create_view(&wgpu::TextureViewDescriptor {
            label: Some("particle sprite atlas mip"),
            base_mip_level: mip,
            mip_level_count: Some(1),
            ..Default::default()
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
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
            let group = cache
                .groups
                .entry((slot as u32, mip))
                .or_insert_with(|| source_bind_group(device, blit, source, mip));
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
            pass.set_bind_group(0, Some(&*group), &[]);
            pass.draw(0..BLIT_VERTICES, 0..1);
        }
    }
    cache.signature = sources.to_vec();
    Some(encoder.finish())
}

/// Binds source mip `mip` as level `0` and the material's own sampler.
fn source_bind_group(
    device: &wgpu::Device,
    blit: &ParticleSpriteBlit,
    source: &SpriteSource,
    mip: u32,
) -> wgpu::BindGroup {
    let source_mip = mip.min(source.texture.mip_level_count().saturating_sub(1));
    let source_view = source.texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("particle sprite atlas source mip"),
        base_mip_level: source_mip,
        mip_level_count: Some(1),
        ..Default::default()
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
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
        ],
    })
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
    let active = active_sprite_materials(emitters);
    bindings.prepare(device, &active);
    if bindings.slots().is_empty() {
        return None;
    }
    let sources = sprite_sources(bindings, frame_texture, textured);
    let tile_size = sprite_tile_size(&sources);
    if bindings.blit.is_none() {
        bindings.blit = Some(ParticleSpriteBlit::new(device));
    }
    let blit = bindings.blit.as_ref()?;
    let cache = create_sprite_atlas(
        device,
        &mut bindings.atlas,
        tile_size,
        SPRITE_ATLAS_GRID,
        &sources,
    )?;
    if let Some(command) =
        blit_sprite_tiles(device, cache, &sources, tile_size, SPRITE_ATLAS_GRID, blit)
    {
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
    }
    let slots = sprite_atlas_tiles(&sources, tile_size, SPRITE_ATLAS_GRID);
    Some(ParticleSpriteAtlas {
        view: cache.view.clone(),
        sampler: cache.sampler.clone(),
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

    fn step(bindings: &mut ParticleSpriteBindings, dt: f32, emitters: &[EmitterInstance]) {
        bindings.begin_frame(dt);
        let active = active_sprite_materials(emitters);
        bindings.refresh(&active);
        bindings.assign_slots(&active.iter().map(|(index, _)| *index).collect::<Vec<_>>());
    }

    #[test]
    fn bindings_expire_only_after_the_grace_window() {
        let mut bindings = ParticleSpriteBindings::default();
        let first = MaterialIdx::from_raw(1);
        let second = MaterialIdx::from_raw(2);
        bindings.begin_frame(0.5);
        bindings.refresh(&[(first, 3.0)]);
        bindings.assign_slots(&[first]);
        assert_eq!(bindings.slots().get(&first), Some(&1));
        bindings.begin_frame(1.0);
        assert!(bindings.slots().contains_key(&first));
        bindings.begin_frame(2.0);
        assert!(!bindings.slots().contains_key(&first));
        bindings.refresh(&[(second, 3.0)]);
        bindings.assign_slots(&[second]);
        assert_eq!(
            bindings.slots().get(&second),
            Some(&1),
            "released slot is reused by a later material"
        );
    }

    #[test]
    fn active_emitters_refresh_pinned_slots_every_frame() {
        let mut bindings = ParticleSpriteBindings::default();
        let material = MaterialIdx::from_raw(1);
        let emitters = [emitter(1, Some(material))];
        // Default lifetime is [1, 2], so grace is 4 s; 12 * 0.5 s crosses it.
        for _ in 0..12 {
            step(&mut bindings, 0.5, &emitters);
            assert_eq!(
                bindings.slots().get(&material),
                Some(&1),
                "an active emitter must renew its own pin"
            );
        }
    }

    #[test]
    fn per_material_grace_survives_disappearance_of_long_lived_emitter() {
        let mut bindings = ParticleSpriteBindings::default();
        let long_material = MaterialIdx::from_raw(1);
        let short_material = MaterialIdx::from_raw(2);
        let later_material = MaterialIdx::from_raw(3);
        let mut long = emitter(1, Some(long_material));
        long.emitter.lifetime = [1.0, 30.0];
        let mut short = emitter(2, Some(short_material));
        short.emitter.lifetime = [1.0, 1.0];
        step(&mut bindings, 0.5, &[long.clone(), short.clone()]);
        assert_eq!(bindings.slots().get(&long_material), Some(&1));
        assert_eq!(bindings.slots().get(&short_material), Some(&2));

        // Long emitter disappears; the remaining 1 s emitter's 3 s grace must
        // not shorten the 32 s grace pinned to the long-lived material.
        for _ in 0..8 {
            step(&mut bindings, 0.5, &[short.clone()]);
        }
        assert_eq!(
            bindings.slots().get(&long_material),
            Some(&1),
            "long-lived particles still pin their slot"
        );
        assert_eq!(bindings.slots().get(&short_material), Some(&2));

        for _ in 0..30 {
            step(&mut bindings, 1.0, &[short.clone()]);
        }
        assert!(
            !bindings.slots().contains_key(&long_material),
            "the pin is released once its own grace elapses"
        );
        assert_eq!(bindings.slots().get(&short_material), Some(&2));
        let mut later = emitter(3, Some(later_material));
        later.emitter.lifetime = [1.0, 1.0];
        step(&mut bindings, 0.5, &[short, later]);
        assert_eq!(
            bindings.slots().get(&later_material),
            Some(&1),
            "the recycled slot is reused"
        );
    }

    #[test]
    fn active_sprite_materials_cover_sub_emitters_and_their_lifetimes() {
        assert_eq!(life_grace(2.0), 4.0);
        assert_eq!(life_grace(30.0), 32.0);
        assert_eq!(life_grace(0.0), 2.0);
        let mut parent = emitter(1, Some(MaterialIdx::from_raw(1)));
        parent.emitter.lifetime = [1.0, 1.0];
        parent.emitter.enabled = false;
        parent.emitter.sub_emitter = Some(crate::particles::SubEmitter {
            on: crate::particles::SubEmitterEvent::Death,
            count: 1,
            emitter: Box::new(crate::particles::ParticleEmitter {
                texture: Some(MaterialIdx::from_raw(2)),
                lifetime: [1.0, 30.0],
                ..Default::default()
            }),
        });
        let active = active_sprite_materials(&[parent]);
        assert_eq!(active, vec![(MaterialIdx::from_raw(2), 32.0)]);
    }

    /// Coarse atlas mips must be built from each source's own mip into its
    /// tile, not downsampled from the whole atlas (which would mix neighbours).
    #[test]
    fn tile_mips_do_not_bleed_across_neighbours() {
        let Some((device, queue)) = crate::try_headless_device() else {
            return;
        };
        let source = |rgba: [u8; 4]| -> SpriteSource {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("atlas mip source"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4),
                    rows_per_image: Some(1),
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            let sampler = device.create_sampler(
                &crate::flags::SamplerKind::LinearRepeat(crate::flags::AnisotropyLevel::OFF)
                    .descriptor(),
            );
            SpriteSource {
                texture,
                width: 1,
                height: 1,
                sampler,
                anisotropy: 1,
            }
        };
        let sources = vec![
            Some(source([255, 0, 0, 255])),
            Some(source([0, 255, 0, 255])),
        ];
        let blit = ParticleSpriteBlit::new(&device);
        let mut cache = None;
        let grid = super::super::SPRITE_ATLAS_GRID;
        let tile_size = 4;
        let cache = create_sprite_atlas(&device, &mut cache, tile_size, grid, &sources)
            .expect("creates a reusable atlas cache");
        let command = blit_sprite_tiles(&device, cache, &sources, tile_size, grid, &blit)
            .expect("first pack blits the sources");
        queue.submit([command]);

        // Mip 2 has one texel per tile, so row 0 is [red, green, white, white].
        let bytes_per_row: u32 = 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("atlas mip readback"),
            size: u64::from(bytes_per_row) * u64::from(grid),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &cache.texture,
                mip_level: 2,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(grid),
                },
            },
            wgpu::Extent3d {
                width: grid,
                height: grid,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let pixels = slice.get_mapped_range().unwrap().to_vec();
        buffer.unmap();
        assert_eq!(&pixels[0..4], &[255, 0, 0, 255], "tile 0 mip stays red");
        assert_eq!(&pixels[4..8], &[0, 255, 0, 255], "tile 1 mip stays green");
        assert_eq!(
            &pixels[8..12],
            &[255, 255, 255, 255],
            "empty tile stays white"
        );
    }
}
