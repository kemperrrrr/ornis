// qual:allow(srp, file_length=1050) reason: "one staging module: custom/skinned mesh uploads, the instance slot map, every draw-recording variant, the attach motion staging and the animated DAG entry registration and refresh are the renderer's mesh seam"
//! Custom and skinned mesh upload, staging, and draw recording (color and shadow entries) for `Renderer3D`.
mod validation;
pub(crate) use validation::validate_rows;

use super::gbuffer::GbufferResolveSlot;
use super::shadows::CUBE_FACE_COUNT;
use super::*;
use crate::antialias::MotionValidity;
use crate::extraction::MeshPose;
use crate::ik::{AttachPalette, AttachStage};
use ornis_assets::cluster_dag::{ClusterDag, DagSkin};
use ornis_core::Entity;
/// Skin influence lanes per vertex: the width of the joint/weight
/// rows the bind upload and the animated DAG refresh convert
/// through (`DagSkin` lanes).
const INFLUENCE_LANES: usize = 4;
/// XYZ components of one bind position row.
const POSITION_COMPONENTS: usize = 3;
/// Upload one inline `MeshDesc::Custom` soup as its own [`Mesh`].
///
/// Per-entity path: each Custom entity owns its vertex/index buffers (the
/// shared sphere mesh never stands in for custom geometry). CPU-side
/// conversion is deduplicated upstream by the extraction's
/// [`crate::mesh_upload::SoupCache`] (identical soups convert once per
/// frame — see [`crate::mesh_upload::SoupHash`] and the per-soup budget
/// on [`crate::mesh_upload::custom_vertices`]), so this function only
/// moves the already-converted arrays into buffers created exactly like
/// [`crate::mesh::create_sphere`].
/// Edge direction stays one-way (`ornis-render` depends on
/// `ornis-mesh-editor`, never the reverse).
///
/// # Errors
///
/// Returns [`crate::mesh_upload::UploadError::EmptyMesh`] when either slice
/// is empty, [`crate::mesh_upload::UploadError::InvalidMesh`] when the soup
/// fails validation — callers skip the entity, never a stub mesh.
pub fn upload_custom_mesh(
    device: &wgpu::Device,
    positions: &[[f32; 3]],
    indices: &[u32],
) -> Result<Mesh, crate::mesh_upload::UploadError> {
    let (vertices, indices) = crate::mesh_upload::custom_vertices(positions, indices)?;
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("custom mesh vertex buffer"),
        contents: bytemuck::cast_slice(&vertices),
        // `STORAGE` too, so the morph compute pre-pass can read the base
        // vertex buffer (render::morph::MorphCompute); classic draws still
        // read it as `VERTEX`. No behavior change for non-morph draws.
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("custom mesh index buffer"),
        contents: bytemuck::cast_slice(&indices),
        // `STORAGE` too for the triangle culling of #235 (see
        // `renderer::triangle_cull`).
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::STORAGE,
    });
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        num_indices: indices.len() as u32,
        vertex_count: vertices.len() as u32,
        // Never in the culled shared batch (#337): unbounded.
        bounding_radius: f32::INFINITY,
        lods: Vec::new(),
    })
}

/// Upload interleaved [`SkinnedVertex`] rows as their own [`Mesh`].
///
/// GPU-draw path for [`SkinningMode::Gpu`](ornis_animation::SkinningMode)
/// entries: the rows come from
/// [`CustomMeshEntry::skinned_gpu_vertices`](crate::extraction::CustomMeshEntry::skinned_gpu_vertices)
/// (bind-pose vertices plus staged influences) and draw through the
/// skinned pipeline, which reads locations 0–5 from this single buffer.
/// Buffers are created exactly like [`upload_custom_mesh`].
///
/// # Errors
///
/// Returns [`crate::mesh_upload::UploadError::EmptyMesh`] when either slice
/// is empty, [`crate::mesh_upload::UploadError::InvalidMesh`] when the
/// index list is not a multiple of three or points past the vertices —
/// callers skip the entry, never a stub mesh.
pub fn upload_skinned_mesh(
    device: &wgpu::Device,
    vertices: &[SkinnedVertex],
    indices: &[u32],
) -> Result<Mesh, crate::mesh_upload::UploadError> {
    validate_rows(vertices.len(), indices)?;
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("skinned mesh vertex buffer"),
        contents: bytemuck::cast_slice(vertices),
        // `STORAGE` too for the morph compute pre-pass (see `upload_custom_mesh`).
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("skinned mesh index buffer"),
        contents: bytemuck::cast_slice(indices),
        // `STORAGE` too for the triangle culling of #235 (see
        // `renderer::triangle_cull`).
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::STORAGE,
    });
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        num_indices: indices.len() as u32,
        vertex_count: vertices.len() as u32,
        // Never in the culled shared batch (#337): unbounded.
        bounding_radius: f32::INFINITY,
        lods: Vec::new(),
    })
}

/// Upload already-converted classic [`Vertex`] rows as their own [`Mesh`].
///
/// Production path for [`CustomMeshEntry`](crate::extraction::CustomMeshEntry)
/// vertices: the extraction's [`SoupCache`](crate::mesh_upload::SoupCache)
/// already converted the soup (normals, box-projection UVs, fallback
/// tangents), so this only moves the rows into buffers created exactly like
/// [`upload_custom_mesh`]. Classic-row counterpart of
/// [`upload_skinned_mesh`] with the same validation shape.
///
/// # Errors
///
/// Returns [`crate::mesh_upload::UploadError::EmptyMesh`] when either slice
/// is empty, [`crate::mesh_upload::UploadError::InvalidMesh`] when the
/// index list is not a multiple of three or points past the vertices —
/// callers skip the entry, never a stub mesh.
pub fn upload_vertex_rows(
    device: &wgpu::Device,
    vertices: &[Vertex],
    indices: &[u32],
) -> Result<Mesh, crate::mesh_upload::UploadError> {
    validate_rows(vertices.len(), indices)?;
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("custom mesh vertex buffer"),
        contents: bytemuck::cast_slice(vertices),
        // `STORAGE` too for the morph compute pre-pass (see `upload_custom_mesh`).
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("custom mesh index buffer"),
        contents: bytemuck::cast_slice(indices),
        // `STORAGE` too for the triangle culling of #235 (see
        // `renderer::triangle_cull`).
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::STORAGE,
    });
    Ok(Mesh {
        vertex_buffer,
        index_buffer,
        num_indices: indices.len() as u32,
        vertex_count: vertices.len() as u32,
        // Never in the culled shared batch (#337): unbounded.
        bounding_radius: f32::INFINITY,
        lods: Vec::new(),
    })
}

/// One staged per-entity custom mesh: its GPU buffers plus the instance and
/// the resolved color/depth draw decisions.
///
/// Produced per frame by
/// [`Renderer3D::stage_custom_meshes`] from
/// [`FrameUpload::custom_meshes`](crate::extraction::FrameUpload);
/// consumed by the `*_with_custom` draw methods through
/// [`CustomGbufferDraw`]. Entries that fail upload are skipped before this
/// is built — a staged entry always draws, never a stub.
pub struct StagedCustomMesh {
    /// Stable owner identity for previous-transform and palette lookup.
    pub entity: Entity,
    /// Per-entity GPU buffers (classic or interleaved skinned rows). For an
    /// entry with active morphs this is the **morphed** output buffer.
    pub mesh: Mesh,
    /// Morph compute pre-pass of this entry, recorded once per frame before
    /// the colour and depth passes read [`StagedCustomMesh::mesh`]. [`None`]
    /// for entries without active morphs (and for CPU-blended ones, whose
    /// morph `skel_skin_cpu` already applied).
    pub morph: Option<crate::morph::MorphDraw>,
    /// IK compute pre-pass of this entry (issue #381): the staged pre-IK
    /// inputs whose solve writes this entry's palette slot before any draw
    /// reads it. [`None`] for entries on the CPU IK path. Shared across the
    /// meshes of one skeleton root.
    pub ik: Option<crate::ik::Shared<crate::ik::IkDraw>>,
    /// Model/normal matrices plus the merged-material-table index.
    pub instance: InstanceData,
    /// Reliability of the previous vertex position for TAA reprojection.
    pub motion_valid: MotionValidity,
    /// Color-draw decision (`Gpu` binds the staged palette slot).
    pub draw: SkinnedDraw,
    /// Depth-pre-pass decision (same rule, shadow failure variant).
    pub shadow: SkinnedDraw,
    /// Detail level the color passes draw (#126): `0` when staged, set by
    /// [`Renderer3D::select_custom_lods`]. The shadow views draw the
    /// [`ShadowLod`](crate::ShadowLod) level of it (#373,
    /// [`CustomGbufferDraw::shadow_level`]).
    pub lod: u8,
}

impl StagedCustomMesh {
    /// Index range the color passes draw ([`Mesh::lod`] of
    /// [`Self::lod`]; the whole mesh when it has no levels).
    #[must_use]
    pub fn color_level(&self) -> crate::mesh::LodLevel {
        self.mesh.lod(usize::from(self.lod))
    }
}

/// One custom draw inside a shared g-buffer/shadow/forward pass: the staged
/// mesh plus its slot in the uploaded per-object buffer.
///
/// Slots are dense: sphere instances occupy `0..instance_count`, custom
/// instances follow in extraction order (see
/// [`Renderer3D::stage_custom_meshes`]), so each entry draws the
/// single-instance range `instance_slot..instance_slot + 1` — no per-draw
/// `queue.write_buffer` rewrite of slot 0, which would collapse every draw
/// onto the last-written instance under a single ordered submit.
#[derive(Clone, Copy)]
pub struct CustomGbufferDraw<'a> {
    /// Staged per-entity mesh (classic or skinned rows).
    pub mesh: &'a Mesh,
    /// Per-object slot holding this entry's instance.
    pub instance_slot: u32,
    /// Color-draw decision for this entry.
    pub draw: SkinnedDraw,
    /// Depth-pre-pass decision for this entry.
    pub shadow: SkinnedDraw,
    /// Morph compute pre-pass of this entry, when it has active weights.
    ///
    /// The frame records it before any pass draws `mesh` (see
    /// `Renderer3D::render_morph_prepass`), so every pass of the frame —
    /// shadow, g-buffer, forward — reads the same morphed rows.
    pub morph: Option<&'a crate::morph::MorphDraw>,
    /// IK compute pre-pass of this entry (issue #381), when the root runs
    /// `IK → FK → palette` on the GPU. Recorded before the shadow and
    /// g-buffer passes, which read the palette it writes.
    pub ik: Option<&'a crate::ik::IkDraw>,
    /// Detail level the g-buffer and forward passes draw (see
    /// [`StagedCustomMesh::lod`]); the shadow views draw
    /// [`Self::shadow_level`].
    pub lod: u8,
}

impl CustomGbufferDraw<'_> {
    /// Index range of the color draws ([`Mesh::lod`] of [`Self::lod`]).
    #[must_use]
    pub fn color_level(&self) -> crate::mesh::LodLevel {
        self.mesh.lod(usize::from(self.lod))
    }

    /// Index range of the shadow draws under `shadow` (#373): the
    /// [`ShadowLod::level`](crate::ShadowLod::level) of [`Self::lod`],
    /// at most the mesh's coarsest level.
    #[must_use]
    pub fn shadow_level(&self, shadow: crate::ShadowLod) -> crate::mesh::LodLevel {
        let top = self.mesh.lods.len().saturating_sub(1);
        let top = u8::try_from(top).unwrap_or(u8::MAX);
        self.mesh.lod(usize::from(shadow.level(self.lod, top)))
    }
}

/// Draw items for `staged` entries whose instances were uploaded at
/// `base_slot..base_slot + staged.len()` (spheres occupy the slots below
/// `base_slot`). Order-preserving: item `i` borrows staged entry `i`.
pub fn custom_draw_items(
    staged: &[StagedCustomMesh],
    base_slot: u32,
) -> Vec<CustomGbufferDraw<'_>> {
    staged
        .iter()
        .enumerate()
        .map(|(index, entry)| CustomGbufferDraw {
            mesh: &entry.mesh,
            instance_slot: base_slot + index as u32,
            draw: entry.draw,
            shadow: entry.shadow,
            morph: entry.morph.as_ref(),
            ik: entry.ik.as_deref(),
            lod: entry.lod,
        })
        .collect()
}

fn staged_motion_validity(
    requested: MotionValidity,
    gpu_skinning: bool,
    gpu_draw: bool,
    palette_validity: Option<MotionValidity>,
) -> MotionValidity {
    if requested == MotionValidity::Invalid
        || (gpu_skinning && (!gpu_draw || palette_validity != Some(MotionValidity::Valid)))
    {
        MotionValidity::Invalid
    } else {
        MotionValidity::Valid
    }
}

/// One attached object resolved for staging: its entity and final
/// per-object slot.
type AttachedSlot = (Entity, u32);
/// Motion gate of one attached object: its entity and whether the attach
/// history can reproject it.
type AttachValidity = (Entity, MotionValidity);

/// Palette target of every staged skinned entry that draws through a palette:
/// entity → slot and joint count, the fields the attach pass needs.
///
/// Only entries with a staged palette handle qualify (GPU skinning that really
/// draws); a CPU-skinned target keeps the per-object patch.
fn attach_palettes(
    entries: &[CustomMeshEntry],
    slots: &[Option<PaletteHandle>],
) -> std::collections::HashMap<Entity, AttachPalette> {
    entries
        .iter()
        .zip(slots)
        .filter_map(|(entry, handle)| {
            let handle = (*handle)?;
            let joints = match (&entry.ik, &entry.joint_palette) {
                (Some(ik), _) => *ik.roots.get(crate::ik::META_JOINT_COUNT as usize)?,
                (None, Some(palette)) => palette.len() as u32,
                (None, None) => return None,
            };
            (joints > 0).then_some((
                entry.entity,
                AttachPalette {
                    slot: handle.get(),
                    joints,
                },
            ))
        })
        .collect()
}

/// Resolves the attached objects of one IK group against the final slot map:
/// the `(entity, slot)` records the node stage patches (only targets that
/// staged) and the motion validity each gets from the previous frame's
/// attach history.
///
/// An entity without a previous slot has no GPU history to reproject from,
/// so its motion stays invalid even though the record exists; the first
/// frame it draws publishes its model.
fn resolve_attach_targets(
    targets: &[Entity],
    resolved: &std::collections::HashMap<Entity, u32>,
    previous: &std::collections::HashMap<Entity, u32>,
) -> (Vec<AttachedSlot>, Vec<AttachValidity>) {
    let mut staged = Vec::with_capacity(targets.len());
    let mut motion = Vec::with_capacity(targets.len());
    for target in targets {
        let Some(slot) = resolved.get(target).copied() else {
            continue;
        };
        staged.push((*target, slot));
        motion.push((
            *target,
            if previous.contains_key(target) {
                MotionValidity::Valid
            } else {
                MotionValidity::Invalid
            },
        ));
    }
    (staged, motion)
}

/// One entry's registered cluster DAG (see
/// [`Renderer3D::share_entry_cluster_dag`]): the DAG behind an `Arc`
/// (a refresh clones the pointer per frame, never the DAG), and the
/// pose inputs the shared records were last refreshed from — an
/// unchanged palette and influences skip the refit entirely.
pub(super) struct RegisteredDag {
    /// The registered DAG.
    dag: std::sync::Arc<ClusterDag>,
    /// Pose inputs of the last successful refresh, when one took.
    refreshed: Option<RefreshedPose>,
}

/// The pose inputs one successful refresh uploaded, compared whole:
/// any palette, joint or weight change refits the records.
struct RefreshedPose {
    /// The frame palette uploaded.
    palette: Vec<[[f32; 4]; 4]>,
    /// The bind influences' joints uploaded (raw, pre-narrowing).
    joints: Vec<[u32; 4]>,
    /// The bind influences' weights uploaded.
    weights: Vec<[f32; 4]>,
    /// The bind vertex positions uploaded: the mesh cache can
    /// rewrite them in the same buffers at the same vertex count,
    /// so an unchanged palette over moved bind positions refits.
    positions: Vec<[f32; POSITION_COMPONENTS]>,
}

impl Renderer3D {
    /// Skinned g-buffer pipeline: the palette-blend vertex stage
    /// ([`wgsl_vertex_source_skinned`]) with the classic fragment stage and
    /// the same five MRT targets. The bind-group layout carries current and
    /// previous palettes at bindings 3 and 4 (see [`GBUFFER_SKINNED_RESOURCES`]); bind groups
    /// are built per draw (the palette slot differs per entry), so only
    /// the pipeline and layout are retained.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn create_skinned_pipeline(
        device: &wgpu::Device,
        camera_buffer: &wgpu::Buffer,
        per_object_buffer: &wgpu::Buffer,
        material_buffer: &wgpu::Buffer,
        palette_buffer: &wgpu::Buffer,
        previous_palette_buffer: &wgpu::Buffer,
        sample_count: u32,
        depth_compare: wgpu::CompareFunction,
    ) -> (
        wgpu::RenderPipeline,
        wgpu::RenderPipeline,
        wgpu::BindGroupLayout,
    ) {
        // Layout entries come from the skinned pass resource table; the
        // probe bind group below pins the name → buffer mapping (a table
        // gain without an update panics loudly here, never at draw time).
        let bgl_entries: Vec<wgpu::BindGroupLayoutEntry> = GBUFFER_SKINNED_RESOURCES
            .iter()
            .map(|r| shaders::bgl_entry(r, sample_count > 1))
            .collect();
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("skinned gbuffer bind group layout"),
            entries: &bgl_entries,
        });
        // Probe: every table row resolves to a live buffer (same mapping
        // the per-draw groups use).
        let _ = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skinned gbuffer bind group (probe)"),
            layout: &bind_group_layout,
            entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| match r.name {
                "camera" => Some(camera_buffer.as_entire_binding()),
                "per_objects" => Some(per_object_buffer.as_entire_binding()),
                "materials" => Some(material_buffer.as_entire_binding()),
                "palette" => Some(palette_buffer.as_entire_binding()),
                "previous_palette" => Some(previous_palette_buffer.as_entire_binding()),
                _ => None,
            })
            .unwrap_or_default(),
        });

        let vs_module = super::gbuffer::gbuffer_shader_module(
            device,
            "skinned gbuffer vertex",
            wgsl_vertex_source_skinned(),
        );
        let fs_module = super::gbuffer::gbuffer_shader_module(
            device,
            "skinned gbuffer fragment",
            shaders::gbuffer_fragment(),
        );
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinned gbuffer pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let mut targets = vec![
            super::gbuffer::gbuffer_float_target(wgpu::TextureFormat::Rgba8Unorm),
            super::gbuffer::gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            super::gbuffer::gbuffer_integer_target(wgpu::TextureFormat::R16Uint),
            super::gbuffer::gbuffer_float_target(wgpu::TextureFormat::Rg16Float),
            super::gbuffer::gbuffer_float_target(wgpu::TextureFormat::Rgba16Float),
            None,
            None,
        ];
        let create_pipeline = |label: &'static str, targets: &[Option<wgpu::ColorTargetState>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &vs_module,
                    entry_point: Some(skinned_entry_point()),
                    buffers: &[Some(SkinnedVertex::desc())],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &fs_module,
                    entry_point: Some(shaders::gbuffer_generated::FS_ENTRY),
                    targets,
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(depth_compare),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: sample_count,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = create_pipeline("skinned gbuffer pipeline", &targets);
        targets[5] = super::gbuffer::gbuffer_float_target(wgpu::TextureFormat::Rg16Float);
        targets[6] = super::gbuffer::gbuffer_integer_target(wgpu::TextureFormat::R16Uint);
        let motion_pipeline = create_pipeline("skinned gbuffer motion pipeline", &targets);

        (pipeline, motion_pipeline, bind_group_layout)
    }

    /// Render skinned depth pre-passes for one skinned entry: the same
    /// layers and cube faces [`render_shadows`](Self::render_shadows)
    /// covers, drawn with the skinned depth pipelines and the entry's
    /// palette slot — skinned depth, never bind-pose depth.
    ///
    /// The entry instance must already sit in per-object slot 0 (via
    /// [`upload_instances`](Self::upload_instances) or
    /// [`render_skinned_entry`](Self::render_skinned_entry)); a stale
    /// handle records no commands. A no-op without shadowed lights.
    pub fn render_skinned_shadows(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        handle: PaletteHandle,
    ) {
        if handle.index()
            >= self
                .palette_count
                .load(std::sync::atomic::Ordering::Relaxed) as usize
        {
            return;
        }
        let count = self
            .shadow_count
            .load(std::sync::atomic::Ordering::Relaxed)
            .min(SHADOW_LAYERS as u32);
        let cubes = self
            .point_shadow_count
            .load(std::sync::atomic::Ordering::Relaxed)
            .min(POINT_SHADOW_CUBES as u32)
            * u32::from(
                !self
                    .atlas_latched
                    .load(std::sync::atomic::Ordering::Relaxed),
            );
        let cascades = self
            .csm_count
            .load(std::sync::atomic::Ordering::Relaxed)
            .min(CSM_CASCADES as u32);
        if count == 0 && cubes == 0 && cascades == 0 {
            return;
        }
        let per_object = read_lock(&self.per_object_buffer);
        let material = read_lock(&self.material_buffer);
        let palette = read_lock(&self.palette_buffer);
        for layer in 0..count as usize {
            self.render_skinned_shadow_layer(
                device,
                encoder,
                mesh,
                handle,
                &self.skinned_shadow_pipeline,
                &self.shadow_vp_buffers[layer],
                &self.shadow_views[layer],
                &per_object,
                &material,
                &palette,
            );
        }
        for layer in 0..cascades as usize {
            self.render_skinned_shadow_layer(
                device,
                encoder,
                mesh,
                handle,
                &self.skinned_shadow_pipeline,
                &self.csm_vp_buffers[layer],
                &self.csm_views[layer],
                &per_object,
                &material,
                &palette,
            );
        }
        for cube in 0..cubes as usize {
            for face in 0..CUBE_FACE_COUNT {
                let idx = cube * CUBE_FACE_COUNT + face;
                self.render_skinned_shadow_layer(
                    device,
                    encoder,
                    mesh,
                    handle,
                    &self.skinned_shadow_cube_pipeline,
                    &self.shadow_cube_vp_buffers[idx],
                    &self.shadow_cube_views[idx],
                    &per_object,
                    &material,
                    &palette,
                );
            }
        }
    }

    /// One skinned depth-only draw into a shadow view: the light-space VP
    /// goes into the `camera` slot and the entry palette into binding 3.
    /// Shared by 2D layers and cube faces (same layout, mirrored pipeline
    /// for faces).
    #[allow(clippy::too_many_arguments)]
    fn render_skinned_shadow_layer(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        mesh: &Mesh,
        handle: PaletteHandle,
        pipeline: &wgpu::RenderPipeline,
        vp_buffer: &wgpu::Buffer,
        view: &wgpu::TextureView,
        per_object: &wgpu::Buffer,
        material: &wgpu::Buffer,
        palette: &wgpu::Buffer,
    ) {
        let previous_palette = read_lock(&self.previous_palette_buffer);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skinned shadow bind group"),
            layout: &self.skinned_bind_group_layout,
            entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| match r.name {
                "camera" => Some(vp_buffer.as_entire_binding()),
                "per_objects" => Some(per_object.as_entire_binding()),
                "materials" => Some(material.as_entire_binding()),
                "palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                "previous_palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &previous_palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                _ => None,
            })
            .unwrap_or_default(),
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("skinned shadow pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.num_indices, 0, 0..1);
    }

    /// Converted static custom geometry of the plain extraction
    /// ([`crate::extraction::extract_render_data_cached`]), kept across frames
    /// so unchanged meshes reach [`Self::stage_custom_meshes`] as the same
    /// allocations and their staging skips the byte comparison (#379).
    pub(crate) fn plain_geometry(
        &self,
    ) -> std::sync::MutexGuard<'_, crate::extraction::TexturedGeometryCache> {
        self.plain_geometry
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Stages one IK compute record per skeleton root and returns, per
    /// entry, the shared draw record and the previous frame's palette slot
    /// (the motion-history source).
    /// Entries of the same root share one `IkDraw`: the kernel solves once
    /// and writes every slot of the group. The per-root buffers come from
    /// [`IkBufferCache`](crate::ik::IkBufferCache), rewritten in place.
    ///
    /// The attached objects the group patches are resolved against
    /// `resolved` (the final slot of every staged object): their slots key
    /// the GPU attach history, and their motion validity drops to invalid
    /// when the previous frame left no history entry for the same entity.
    fn stage_ik_groups(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entries: &[CustomMeshEntry],
        entry_slots: &[Option<PaletteHandle>],
        resolved: &std::collections::HashMap<Entity, u32>,
    ) -> Vec<Option<crate::ik::Shared<crate::ik::IkDraw>>> {
        let mut groups: Vec<(&crate::ik::IkEntry, Vec<(usize, u32)>)> = Vec::new();
        let mut group_of: std::collections::HashMap<*const crate::ik::IkEntry, usize> =
            std::collections::HashMap::new();
        for (index, entry) in entries.iter().enumerate() {
            let (Some(input), Some(slot)) = (entry.ik.as_deref(), entry_slots[index]) else {
                continue;
            };
            let key = input as *const crate::ik::IkEntry;
            let position = *group_of.entry(key).or_insert_with(|| {
                groups.push((input, Vec::new()));
                groups.len() - 1
            });
            groups[position].1.push((index, slot.get()));
        }
        let mut ik_draws: Vec<Option<crate::ik::Shared<crate::ik::IkDraw>>> =
            (0..entries.len()).map(|_| None).collect();
        let palettes = attach_palettes(entries, entry_slots);
        let previous_attach = read_lock(&self.previous_attach_slots);
        let mut staged_attach: std::collections::HashMap<Entity, u32> =
            std::collections::HashMap::new();
        let mut attach_motion: std::collections::HashMap<Entity, MotionValidity> =
            std::collections::HashMap::new();
        for (input, members) in groups {
            let slots: Vec<u32> = members.iter().map(|(_, slot)| *slot).collect();
            let history: Vec<(u32, u32)> = members
                .iter()
                .filter_map(|(index, slot)| {
                    read_lock(&self.previous_ik_slots)
                        .get(&entries[*index].entity)
                        .map(|previous| (*previous, *slot))
                })
                .collect();
            // Attached objects this group patches: their final slot is known
            // now, and the previous slot (if any) is the GPU history source.
            // A skinned one also names its palette, so the attach pass can
            // compose the node delta inside the skeleton's palette (#563).
            let (attach_targets, motion) =
                resolve_attach_targets(&input.attach_targets, resolved, &previous_attach);
            let attach_targets: Vec<AttachStage> = attach_targets
                .into_iter()
                .map(|(entity, instance_slot)| AttachStage {
                    entity,
                    instance_slot,
                    palette: palettes.get(&entity).copied(),
                })
                .collect();
            for target in &attach_targets {
                staged_attach.insert(target.entity, target.instance_slot);
            }
            attach_motion.extend(motion);
            let nodes = input.nodes_with_slots(resolved);
            let draw = {
                let mut ik_cache = self
                    .ik_buffer_cache
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                crate::ik::Shared::new(ik_cache.stage_group(
                    device,
                    queue,
                    crate::ik::IkStage {
                        entry: input,
                        nodes: &nodes,
                        slots: &slots,
                        history,
                        attach_targets,
                    },
                ))
            };
            for (index, _) in members {
                ik_draws[index] = Some(crate::ik::Shared::clone(&draw));
            }
        }
        // A palette the attach pass patches but no IK draw publishes still has
        // GPU history when the object was attached last frame: the prepass
        // copies its patched palette back into the previous-palette buffer.
        // Without that history the CPU previous palette does not know the
        // delta, so the motion stays invalid instead of reprojecting stale
        // data.
        let published: std::collections::HashSet<u32> = ik_draws
            .iter()
            .flatten()
            .flat_map(|draw| draw.palette_slots.iter().copied())
            .collect();
        let previous_attach_palette = read_lock(&self.previous_attach_palette_slots);
        for (entity, validity) in attach_motion.iter_mut() {
            if let Some(palette) = palettes.get(entity)
                && !published.contains(&palette.slot)
                && !previous_attach_palette.contains_key(entity)
            {
                *validity = MotionValidity::Invalid;
            }
        }
        // An object that drew through an attach-patched palette last frame
        // but is not attached this frame gets no GPU copy now: unless an IK
        // draw publishes its palette, the CPU previous palette misses last
        // frame's delta and the motion must not reuse it.
        for entity in previous_attach_palette.keys() {
            if staged_attach.contains_key(entity) {
                continue;
            }
            if let Some(palette) = palettes.get(entity)
                && !published.contains(&palette.slot)
            {
                attach_motion.insert(*entity, MotionValidity::Invalid);
            }
        }
        drop(previous_attach_palette);
        drop(previous_attach);
        *write_lock(&self.staged_attach_slots) = staged_attach;
        *write_lock(&self.attach_motion) = attach_motion;
        ik_draws
    }

    /// The motion-vector validity of the staged attached objects (see
    /// [`Self::stage_custom_meshes_at`]): their per-object records are
    /// patched on the GPU, so the host can only trust the history the
    /// attach pass will actually rotate in.
    pub(crate) fn attach_motion(
        &self,
    ) -> std::collections::HashMap<Entity, crate::antialias::MotionValidity> {
        read_lock(&self.attach_motion).clone()
    }

    /// Stage one frame's custom entries into per-entity GPU meshes.
    ///
    /// Production upload for
    /// [`FrameUpload::custom_meshes`](crate::extraction::FrameUpload)
    /// (called from `RenderSubmit`): GPU-mode entries upload their joint
    /// palette ([`palette_upload_bytes`], one slot per entry, in order)
    /// plus interleaved rows ([`upload_skinned_mesh`]); every other entry
    /// uploads its converted rows ([`upload_vertex_rows`]). Draw decisions
    /// come from [`CustomMeshEntry::draw`](crate::extraction::CustomMeshEntry::draw)
    /// / `shadow_draw` with the uploaded handle — a `MissingPalette` /
    /// `ShadowWithoutPalette` failure degrades to [`SkinnedDraw::Cpu`],
    /// never a panic and never a stub draw (unreachable for extracted
    /// entries — the extraction and upload staging limits agree —
    /// defensive only). Entries whose buffers fail
    /// validation, or GPU entries without interleaved rows, are skipped
    /// (no sphere stub, no invented geometry).
    ///
    /// Caching: GPU buffers are kept per entity across frames by the
    /// renderer's custom-mesh cache (`mesh_cache`): unchanged contents
    /// skip the upload (recognized by handle when they are the same
    /// allocations as last frame, else by their bytes), changed contents that fit go through
    /// `queue.write_buffer`, only growth reallocates, and entities not
    /// staged this call are evicted. Call once per frame and submit the
    /// result before the next call (the next call rewrites the same
    /// buffers).
    ///
    /// Deterministic: output order matches `entries` order (dense lane
    /// order); no randomness. The caller uploads
    /// `staged.iter().map(|entry| &entry.instance)` contiguously after
    /// the sphere instances and builds [`custom_draw_items`] over the
    /// result, so slots stay dense.
    ///
    /// This entry knows no sphere-instance slots: node-attached objects that
    /// are drawn as shared sphere instances keep their CPU matrices here.
    /// Production uses the slot-aware variant, which resolves them.
    // qual:api reason: public staging entry the gates and external render hosts call; production uses the slot-aware variant below
    pub fn stage_custom_meshes(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entries: &[CustomMeshEntry],
    ) -> Vec<StagedCustomMesh> {
        self.stage_custom_meshes_at(device, queue, entries, &[], 0)
    }

    /// [`Self::stage_custom_meshes`] with the per-object slots already known
    /// for the sphere instances (`known_slots`) and the first custom slot
    /// (`custom_base`).
    ///
    /// The GPU-IK node stage patches the per-object records of attached
    /// objects; their slots are only final here, after the staging loop
    /// decided which custom entries draw. Attachments whose target did not
    /// stage are dropped by [`IkEntry::nodes_with_slots`](crate::ik::IkEntry::nodes_with_slots).
    // qual:allow(iosp) reason: "one staging pass: palettes, per-entry uploads, the resolved slot map and the grouped IK stage are the frame's sequence"
    // qual:allow(complexity, max_function_lines=150) reason: "one staging pass: palette staging, the per-entry loop with its skip verdicts, then the IK grouping over the final slots"
    // qual:allow(complexity, max_cognitive=21) reason: "the loop carries the draw/shadow verdicts and the cache skip branches; splitting it would hide which entries reached the list"
    pub fn stage_custom_meshes_at(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entries: &[CustomMeshEntry],
        known_slots: &[(Entity, u32)],
        custom_base: u32,
    ) -> Vec<StagedCustomMesh> {
        // Stage GPU palettes in entry order; absent entries fall back to CPU.
        // A GPU-IK entry stages a zero slot: the IK compute pass overwrites it
        // before any draw reads it, but the handle has to exist now.
        let palette_bytes: Vec<Option<Vec<u8>>> = entries
            .iter()
            .map(|entry| match entry.skinning {
                SkinningMode::Gpu => match (&entry.joint_palette, &entry.ik) {
                    (Some(palette), _) => palette_upload_bytes(palette).ok(),
                    (None, Some(_)) => Some(vec![0u8; PALETTE_BYTE_SIZE]),
                    _ => None,
                },
                SkinningMode::Cpu => None,
            })
            .collect();
        let mut staged_palette_entities = Vec::with_capacity(entries.len());
        let staged_palettes: Vec<Vec<u8>> = entries
            .iter()
            .zip(&palette_bytes)
            .filter_map(|(entry, bytes)| {
                bytes.as_ref().map(|bytes| {
                    staged_palette_entities.push(entry.entity);
                    bytes.clone()
                })
            })
            .collect();
        let (handles, palette_motion_validity) = self.upload_skin_palettes_with_entities(
            device,
            queue,
            &staged_palettes,
            &staged_palette_entities,
        );
        // One cursor keeps handles and validity aligned across CPU entries.
        let mut palette_cursor = 0usize;
        let mut entry_slots: Vec<Option<PaletteHandle>> = Vec::with_capacity(entries.len());
        let mut entry_palette_validity: Vec<Option<MotionValidity>> =
            Vec::with_capacity(entries.len());
        for bytes in &palette_bytes {
            if bytes.is_some() {
                entry_slots.push(handles.get(palette_cursor).copied());
                entry_palette_validity.push(palette_motion_validity.get(palette_cursor).copied());
                palette_cursor += 1;
            } else {
                entry_slots.push(None);
                entry_palette_validity.push(None);
            }
        }
        // Motion history is read before staging: the decision only needs the
        // previous frame's palette slot per entry.
        let ik_previous: Vec<Option<u32>> = entries
            .iter()
            .map(|entry| {
                read_lock(&self.previous_ik_slots)
                    .get(&entry.entity)
                    .copied()
            })
            .collect();
        let mut staged = Vec::with_capacity(entries.len());
        // Entry index behind each staged mesh (staging may skip entries).
        let mut staged_entries: Vec<usize> = Vec::with_capacity(entries.len());
        {
            let mut cache = write_lock(&self.custom_mesh_cache);
            cache.begin_frame(!self.lod_selection().is_off());
            for (index, entry) in entries.iter().enumerate() {
                let handle = entry_slots[index];
                let palette_motion_valid = entry_palette_validity[index];
                let draw = entry.draw(handle).unwrap_or(SkinnedDraw::Cpu);
                let shadow = entry.shadow_draw(handle).unwrap_or(SkinnedDraw::Cpu);
                if entry.skinning.is_gpu() && matches!(draw, SkinnedDraw::Cpu) {
                    self.invalidate_skin_palette_history(entry.entity);
                }
                let motion_valid = if entry.ik.is_some() {
                    // The palette never reaches the host: motion is valid only
                    // when last frame's slot can be copied as history on the GPU.
                    if ik_previous[index].is_some() {
                        MotionValidity::Valid
                    } else {
                        MotionValidity::Invalid
                    }
                } else {
                    staged_motion_validity(
                        entry.motion_valid,
                        entry.skinning.is_gpu(),
                        matches!(draw, SkinnedDraw::Gpu(_)),
                        palette_motion_valid,
                    )
                };
                let gpu_draw = matches!(draw, SkinnedDraw::Gpu(_));
                let morph = entry
                    .morph_stage
                    .as_ref()
                    .filter(|_| gpu_draw || !entry.skinning.is_gpu());
                let Some(staged_entry) = cache.stage_entry(device, queue, entry, gpu_draw, morph)
                else {
                    self.invalidate_skin_palette_history(entry.entity);
                    continue;
                };
                let Ok(staged_entry) = staged_entry else {
                    if entry.skinning.is_gpu() {
                        self.invalidate_skin_palette_history(entry.entity);
                    }
                    continue;
                };
                staged_entries.push(index);
                staged.push(StagedCustomMesh {
                    entity: entry.entity,
                    mesh: staged_entry.mesh,
                    morph: staged_entry.morph,
                    // The IK pass owns this entry's palette slot; the grouped
                    // solve is staged below, once every slot is final.
                    ik: None,
                    instance: entry.instance,
                    motion_valid,
                    draw,
                    shadow,
                    lod: 0,
                });
            }
            cache.end_frame();
        }
        // Every drawn entity's final per-object slot: the known sphere slots
        // plus the staged customs in draw order. The IK node stage resolves
        // its attachment records through this map.
        let mut resolved: std::collections::HashMap<Entity, u32> =
            known_slots.iter().copied().collect();
        for (staged_index, entry_index) in staged_entries.iter().enumerate() {
            resolved.insert(
                entries[*entry_index].entity,
                custom_base + staged_index as u32,
            );
        }
        // Group the entries by their shared GPU-IK record: one solve writes
        // every mesh's palette slot of the root (the extraction packs the
        // record once per root).
        let ik_draws = self.stage_ik_groups(device, queue, entries, &entry_slots, &resolved);
        let mut ik_slots: Vec<(Entity, u32)> = Vec::new();
        for (staged_index, entry_index) in staged_entries.iter().enumerate() {
            staged[staged_index].ik = ik_draws[*entry_index].clone();
            if let (Some(slot), Some(_)) =
                (entry_slots[*entry_index], entries[*entry_index].ik.as_ref())
            {
                ik_slots.push((entries[*entry_index].entity, slot.get()));
            }
        }
        // The window staging owns this map: it is the only caller of
        // `stage_ik_groups`, and a texture-camera pass reuses the staged draws
        // rather than re-staging, so it never replaces the full set with its
        // filtered subset.
        if !ik_slots.is_empty() || !read_lock(&self.previous_ik_slots).is_empty() {
            let slots: std::collections::HashMap<Entity, u32> = ik_slots.into_iter().collect();
            *write_lock(&self.previous_ik_slots) = slots;
        }
        // Animated DAG hosts (#385): entries that registered a
        // cluster DAG refresh the shared records from this frame's
        // palettes before any draw reads them.
        self.refresh_entry_cluster_dags(device, entries, &staged, &staged_entries);
        staged
    }

    /// Registers `dag` as the cluster DAG of the skinned entry
    /// `entity` (the animated host stage of #385): every later
    /// staging of that entry refreshes the shared records from the
    /// entry's frame palette while its staged mesh is the mesh the
    /// DAG is shared for, so the culling's cut follows the pose.
    /// Registration alone changes nothing: until a host shares the
    /// DAG for the entry's mesh (the bind setter or its posed
    /// sibling) the refreshes are no-ops. The registration lives
    /// until [`remove_entry_cluster_dag`](Self::remove_entry_cluster_dag):
    /// hosts drop it with the entity (the renderer owns no
    /// entity-lifecycle hook, and a subset staging must not drop
    /// entries it merely did not stage this frame), and a staged
    /// mesh that is not the shared one — or a paged shared geometry —
    /// is skipped, never refreshed into another mesh's records.
    // qual:api — public host seam; the animated present path registers its skinned entries here.
    pub fn share_entry_cluster_dag(&self, entity: Entity, dag: ClusterDag) {
        let registered = RegisteredDag {
            dag: std::sync::Arc::new(dag),
            refreshed: None,
        };
        write_lock(&self.entry_cluster_dags).insert(entity, registered);
    }

    /// Drops `entity`'s registered cluster DAG (see
    /// [`Self::share_entry_cluster_dag`]): staging stops refreshing
    /// its records (and forgets the pose they were last refreshed
    /// from); the shared meshlets stay as last refreshed.
    /// Whether one was registered.
    // qual:api — public host seam paired with share_entry_cluster_dag; hosts drop registrations here.
    #[must_use]
    pub fn remove_entry_cluster_dag(&self, entity: Entity) -> bool {
        write_lock(&self.entry_cluster_dags)
            .remove(&entity)
            .is_some()
    }

    /// The DAG registered for `entity`, if any: an `Arc` clone,
    /// taken and released before any setter call (the setters lock
    /// the meshlet state, a different lock) — a refresh never clones
    /// the DAG itself.
    fn entry_cluster_dag(&self, entity: Entity) -> Option<std::sync::Arc<ClusterDag>> {
        read_lock(&self.entry_cluster_dags)
            .get(&entity)
            .map(|registered| registered.dag.clone())
    }

    /// Whether `entity`'s shared records were last refreshed from
    /// exactly `pose` (see [`RefreshedPose`]): an unchanged pose
    /// skips the refit.
    fn entry_dag_current(&self, entity: Entity, pose: &RefreshedPose) -> bool {
        let registered = read_lock(&self.entry_cluster_dags);
        let Some(stored) = registered.get(&entity).and_then(|r| r.refreshed.as_ref()) else {
            return false;
        };
        stored.palette == pose.palette
            && stored.joints == pose.joints
            && stored.weights == pose.weights
            && stored.positions == pose.positions
    }

    /// Records `pose` as the pose `entity`'s shared records were
    /// last refreshed from (see [`RefreshedPose`]).
    fn store_entry_dag_pose(&self, entity: Entity, pose: RefreshedPose) {
        if let Some(registered) = write_lock(&self.entry_cluster_dags).get_mut(&entity) {
            registered.refreshed = Some(pose);
        }
    }

    /// Forgets every registration's refreshed pose: the shared
    /// records changed under them (a setter re-shared them or the
    /// fail-closed drop removed them), so each entry's next staging
    /// refits instead of trusting a pose uploaded into records that
    /// no longer stand. Called from the share/drop seam
    /// (`share_meshlets` / `drop_shared_meshlets` in `share.rs`)
    /// after the meshlet-state lock is released — the refresh never
    /// holds the registration lock across a setter, so the locks
    /// never nest.
    pub(super) fn clear_refreshed_poses(&self) {
        let mut registrations = write_lock(&self.entry_cluster_dags);
        for registered in registrations.values_mut() {
            registered.refreshed = None;
        }
    }

    /// Drops `mesh`'s shared meshlets when they still stand, logging
    /// the drop once (after it the shared mesh no longer matches, so
    /// refreshes stop reaching here): the fail-closed arm of
    /// [`refresh_entry_cluster_dags`](Self::refresh_entry_cluster_dags)
    /// — a pose this frame cannot upload posed must not leave the
    /// previous pose's bounds culling this frame's geometry.
    fn drop_stale_shared_meshlets(&self, mesh: &Mesh, reason: &str) {
        if self.drop_shared_meshlets(mesh) {
            eprintln!("render: DAG refresh refused ({reason}); shared meshlets dropped");
        }
    }

    /// Refreshes the shared DAG records of staged entries that
    /// registered one (the animated host stage of #385, called by
    /// `stage_custom_meshes_at` once per frame before any draw):
    /// an entry staging a GPU palette whose staged mesh is the
    /// shared mesh gets its registered DAG re-uploaded posed (bind
    /// positions, influences and frame palette from the entry), so
    /// the batch prepared next culls for this frame's pose. Staged
    /// meshes pair with entries by staging index (an entity staged
    /// twice refreshes each of its meshes from its own entry), a
    /// pose unchanged since the last successful refresh skips the
    /// refit, and a paged shared geometry is skipped: a posed
    /// re-upload uploads its indices whole and would silently reset
    /// the pool, so paged hosts stay bind-culled until posed
    /// sharing preserves the pool.
    /// Fail-closed per entry: a palette-less entry (CPU blend or
    /// GPU-IK, whose palette never reaches the host), a non-bind
    /// pose, influences disagreeing with the vertices or past the
    /// DAG skin lanes' `u16` joints, or a refused posed upload
    /// drops the shared meshlets (logged once, at the drop) instead
    /// of leaving the previous pose's bounds culling this frame's
    /// geometry — the mesh draws unculled until a setter shares it
    /// again. Falling back to bind records would be no safer: they
    /// bound the bind pose, not this frame's.
    fn refresh_entry_cluster_dags(
        &self,
        device: &wgpu::Device,
        entries: &[CustomMeshEntry],
        staged: &[StagedCustomMesh],
        staged_entries: &[usize],
    ) {
        for (staged, entry_index) in staged.iter().zip(staged_entries.iter()) {
            let entry = &entries[*entry_index];
            let Some(dag) = self.entry_cluster_dag(entry.entity) else {
                continue;
            };
            if !self.shared_meshlets_match(&staged.mesh) || self.shared_is_paged() {
                continue;
            }
            let MeshPose::Bind(influences) = &entry.pose else {
                self.drop_stale_shared_meshlets(&staged.mesh, "the pose is not bind");
                continue;
            };
            let Some(palette) = entry.joint_palette.as_deref() else {
                self.drop_stale_shared_meshlets(&staged.mesh, "no host palette this frame");
                continue;
            };
            if influences.joints.len() != entry.vertices.len()
                || influences.weights.len() != entry.vertices.len()
            {
                self.drop_stale_shared_meshlets(
                    &staged.mesh,
                    "influences disagree with the vertices",
                );
                continue;
            }
            let positions: Vec<[f32; POSITION_COMPONENTS]> = entry
                .vertices
                .iter()
                .map(|vertex| vertex.position)
                .collect();
            let pose = RefreshedPose {
                palette: palette.to_vec(),
                joints: influences.joints.clone(),
                weights: influences.weights.clone(),
                positions,
            };
            if self.entry_dag_current(entry.entity, &pose) {
                continue;
            }
            let narrow = |joint: &[u32; INFLUENCE_LANES]| -> Option<[u16; INFLUENCE_LANES]> {
                Some([
                    u16::try_from(joint[0]).ok()?,
                    u16::try_from(joint[1]).ok()?,
                    u16::try_from(joint[2]).ok()?,
                    u16::try_from(joint[3]).ok()?,
                ])
            };
            let mut joints = Vec::with_capacity(influences.joints.len());
            let mut bounded = true;
            for joint in &influences.joints {
                let Some(lanes) = narrow(joint) else {
                    bounded = false;
                    break;
                };
                joints.push(lanes);
            }
            if !bounded {
                self.drop_stale_shared_meshlets(&staged.mesh, "a joint overflows the u16 lanes");
                continue;
            }
            let skin = DagSkin {
                joints: &joints,
                weights: &influences.weights,
            };
            if self.set_shared_cluster_dag_posed(
                device,
                &staged.mesh,
                &dag,
                &pose.positions,
                &skin,
                palette,
            ) {
                self.store_entry_dag_pose(entry.entity, pose);
            } else {
                self.drop_stale_shared_meshlets(&staged.mesh, "the posed upload refused");
            }
        }
    }

    /// Records every entry's morph compute pre-pass into `encoder`.
    ///
    /// Call **once per frame, before any pass that draws custom geometry** —
    /// the shadow, g-buffer and forward passes all bind the morphed output
    /// buffer, so the compute write must be ordered ahead of them. Because one
    /// morphed buffer serves the colour and the depth pass of the same draw,
    /// the shadow follows the deformation with no extra work: it reads the same
    /// rows.
    ///
    /// Entries without active morphs record nothing (their draws bind the base
    /// rows), and the pass runs before skinning: it morphs the bind pose and
    /// `vs_main_skinned` blends the result.
    ///
    /// Internal: hosts record it through
    /// [`render_custom_prepasses`](Self::render_custom_prepasses).
    pub(crate) fn render_morph_prepass(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        customs: &[CustomGbufferDraw<'_>],
    ) {
        for custom in customs {
            let Some(morph) = custom.morph else {
                continue;
            };
            self.morph_compute.record(
                device,
                encoder,
                crate::morph::MorphBuffers {
                    base: &morph.base,
                    record: &morph.record,
                    params: &morph.params,
                    out: &morph.out,
                },
                morph.vertex_count,
            );
        }
    }

    /// Draw one per-entity custom mesh with its own instance.
    ///
    /// The caller uploads the merged material table once (a custom entry's
    /// `instance.material_index` points into it), draws the shared sphere
    /// batch first, then calls this once per custom entry: the single
    /// instance is uploaded into slot 0 and `mesh` is drawn with count 1.
    /// Rewriting slot 0 per entry is why shared draws must come first;
    /// per-frame cost is one small upload + one draw per custom entity
    /// (no refit budget yet — see PLAN §h). Custom vertex data has no
    /// previous-position stream, so this path marks its motion vector
    /// invalid; TAA keeps the current pixel instead of reusing stale history.
    pub fn render_custom_entry(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        instance: &InstanceData,
    ) {
        self.upload_instances_with_motion_flags(
            device,
            queue,
            std::slice::from_ref(instance),
            &[MotionValidity::Invalid],
            &[],
        );
        self.render_gbuffer(device, encoder, g, mesh, 1);
    }

    /// Draw one per-entity skinned mesh through the skinned pipeline.
    ///
    /// GPU-draw path for one entry: `mesh` holds interleaved
    /// [`SkinnedVertex`] rows (see [`upload_skinned_mesh`]), `instance`
    /// goes into per-object slot 0 (shared draws must come first, same as
    /// [`render_custom_entry`](Self::render_custom_entry)), and `handle`
    /// selects the palette slot uploaded by
    /// [`upload_skin_palettes`](Self::upload_skin_palettes) for binding 3.
    /// A stale handle (at or past the last staged count) records no
    /// commands — exact no-op, never an out-of-bounds bind. The fragment
    /// stage and targets match [`render_gbuffer`](Self::render_gbuffer),
    /// so Cpu and Gpu draws land in the same buffers.
    #[allow(clippy::too_many_arguments)]
    pub fn render_skinned_entry(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        g: &GbufferTargets<'_>,
        mesh: &Mesh,
        instance: &InstanceData,
        handle: PaletteHandle,
    ) {
        if handle.index()
            >= self
                .palette_count
                .load(std::sync::atomic::Ordering::Relaxed) as usize
        {
            return;
        }
        self.upload_instances(device, queue, std::slice::from_ref(instance));
        let palette = read_lock(&self.palette_buffer);
        let previous_palette = read_lock(&self.previous_palette_buffer);
        let per_object = read_lock(&self.per_object_buffer);
        let material = read_lock(&self.material_buffer);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skinned gbuffer bind group"),
            layout: &self.skinned_bind_group_layout,
            entries: &shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| match r.name {
                "camera" => Some(self.camera_buffer.as_entire_binding()),
                "per_objects" => Some(per_object.as_entire_binding()),
                "materials" => Some(material.as_entire_binding()),
                "palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                "previous_palette" => Some(wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &previous_palette,
                    offset: handle.byte_offset(),
                    size: std::num::NonZeroU64::new(PALETTE_BYTE_SIZE as u64),
                })),
                _ => None,
            })
            .unwrap_or_default(),
        });
        let mut color_attachments = vec![
            Some(wgpu::RenderPassColorAttachment {
                view: g.albedo,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::Albedo),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.normal,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::Normal),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.material_id,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.world_position,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::WorldPosition),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
            Some(wgpu::RenderPassColorAttachment {
                view: g.material_params,
                depth_slice: None,
                resolve_target: self.gbuffer_resolve_target(GbufferResolveSlot::MaterialParams),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }),
        ];
        let motion = g.motion.is_some() && g.previous_depth.is_some();
        if let (Some(motion), Some(previous_depth)) = (g.motion, g.previous_depth) {
            color_attachments.push(Some(wgpu::RenderPassColorAttachment {
                view: motion,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }));
            color_attachments.push(Some(wgpu::RenderPassColorAttachment {
                view: previous_depth,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }));
        } else {
            // Keep both trailing output slots aligned with the seven-target pipeline.
            color_attachments.push(None);
            color_attachments.push(None);
        }
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("skinned gbuffer pass"),
            color_attachments: &color_attachments,
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: g.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(self.scene_clear_depth()),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        rpass.set_pipeline(if motion {
            &self.skinned_motion_pipeline
        } else {
            &self.skinned_pipeline
        });
        rpass.set_bind_group(0, &bind_group, &[]);
        rpass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        rpass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        rpass.draw_indexed(0..mesh.num_indices, 0, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::*;
    use super::super::*;
    use super::*;
    use ornis_assets::scene::ShadowCast;

    #[test]
    fn attach_targets_resolve_slots_and_history() {
        use ornis_core::Entity;
        let seen = Entity::new(1);
        let fresh = Entity::new(2);
        let unstaged = Entity::new(3);
        let resolved = std::collections::HashMap::from([(seen, 5u32), (fresh, 7u32)]);
        let previous = std::collections::HashMap::from([(seen, 4u32)]);
        let (staged, motion) =
            resolve_attach_targets(&[seen, fresh, unstaged], &resolved, &previous);
        assert_eq!(
            staged,
            vec![(seen, 5), (fresh, 7)],
            "only staged targets are patched"
        );
        assert_eq!(
            motion,
            vec![
                (seen, MotionValidity::Valid),
                (fresh, MotionValidity::Invalid)
            ],
            "motion is trusted only with a previous slot; unstaged targets have none"
        );
    }

    #[test]
    fn staged_motion_validity_requires_matching_previous_data() {
        assert_eq!(
            staged_motion_validity(MotionValidity::Invalid, false, false, None,),
            MotionValidity::Invalid,
        );
        assert_eq!(
            staged_motion_validity(MotionValidity::Valid, false, false, None),
            MotionValidity::Valid,
        );
        assert_eq!(
            staged_motion_validity(
                MotionValidity::Valid,
                true,
                false,
                Some(MotionValidity::Valid),
            ),
            MotionValidity::Invalid,
        );
        assert_eq!(
            staged_motion_validity(
                MotionValidity::Valid,
                true,
                true,
                Some(MotionValidity::Invalid),
            ),
            MotionValidity::Invalid,
        );
        assert_eq!(
            staged_motion_validity(
                MotionValidity::Valid,
                true,
                true,
                Some(MotionValidity::Valid),
            ),
            MotionValidity::Valid,
        );
    }

    #[test]
    fn skinned_pipeline_sources_validate_with_naga() {
        // The skinned pipelines assemble the skinned vertex stage with the
        // classic fragment stage: both modules the renderer compiles must
        // validate (the shadow variants reuse the same vertex module).
        assert_valid_wgsl(
            "skinned_vertex",
            &crate::skinning::wgsl_vertex_source_skinned(),
        );
        assert_valid_wgsl("skinned_fragment", &crate::shaders::gbuffer_fragment());
        assert_eq!(crate::skinning::skinned_entry_point(), "vs_main_skinned");
    }

    #[test]
    fn skinned_upload_rejects_empty_and_bad_indices() {
        // Validation needs a device: skipped headless, like every probe.
        let Some((device, _)) = try_device() else {
            eprintln!("no GPU adapter; skipping skinned upload probe");
            return;
        };
        use crate::mesh_upload::UploadError;
        let vertex = SkinnedVertex {
            position: [0.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
            joints: [0, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        assert!(matches!(
            upload_skinned_mesh(&device, &[], &[0, 1, 2]),
            Err(UploadError::EmptyMesh)
        ));
        assert!(matches!(
            upload_skinned_mesh(&device, &[vertex], &[]),
            Err(UploadError::EmptyMesh)
        ));
        assert!(matches!(
            upload_skinned_mesh(&device, &[vertex], &[0, 1]),
            Err(UploadError::InvalidMesh(_))
        ));
        assert!(matches!(
            upload_skinned_mesh(&device, &[vertex], &[0, 1, 7]),
            Err(UploadError::InvalidMesh(_))
        ));
        assert!(upload_skinned_mesh(&device, &[vertex; 3], &[0, 1, 2]).is_ok());
    }

    /// Skinned color + shadow draws bind the palette and record without
    /// panicking; a stale handle is an exact no-op. Skipped when no
    /// adapter is available.
    #[test]
    fn skinned_entry_renders_and_shadows_without_panic() {
        let Some((device, queue)) = try_device() else {
            eprintln!("no GPU adapter; skipping skinned draw probe");
            return;
        };
        const W: u32 = 64;
        const H: u32 = 64;
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: W,
            height: H,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = Renderer3D::new(&device, &surface_config, 1);
        // Bind-group assembly pins the layout contract: the classic rows
        // plus the current and previous joint palettes.
        assert_eq!(GBUFFER_SKINNED_RESOURCES.len(), 5);
        let palette_row = GBUFFER_SKINNED_RESOURCES
            .iter()
            .find(|r| r.binding == 3)
            .expect("palette at binding 3");
        assert_eq!(palette_row.name, "palette");
        assert_eq!(
            palette_row.visibility,
            wgpu::ShaderStages::VERTEX,
            "palette is vertex-only"
        );
        {
            let per_object = read_lock(&renderer.per_object_buffer);
            let material = read_lock(&renderer.material_buffer);
            let palette = read_lock(&renderer.palette_buffer);
            let previous_palette = read_lock(&renderer.previous_palette_buffer);
            let entries =
                crate::shaders::bind_group_entries(&GBUFFER_SKINNED_RESOURCES, |r| match r.name {
                    "camera" => Some(renderer.camera_buffer.as_entire_binding()),
                    "per_objects" => Some(per_object.as_entire_binding()),
                    "materials" => Some(material.as_entire_binding()),
                    "palette" => Some(palette.as_entire_binding()),
                    "previous_palette" => Some(previous_palette.as_entire_binding()),
                    _ => None,
                })
                .expect("skinned resources resolve");
            assert_eq!(entries.len(), 5);
            assert_eq!(
                entries.iter().map(|e| e.binding).collect::<Vec<_>>(),
                vec![0, 1, 2, 3, 4]
            );
        }

        let mut red = ornis_core::OpenPBRMaterial::dielectric();
        red.base.color_rgb([0.8, 0.2, 0.2]);
        red.specular.roughness(HALF);
        renderer.upload_materials(&device, &queue, &[red]);
        // Identity palette over one triangle: the vertex stage passes the
        // bind pose through (model is identity, like the extraction's
        // skinned entries).
        let row = |position: [f32; 3]| SkinnedVertex {
            position,
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0],
            handedness: [1.0, 0.0],
            joints: [0, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        let mesh = upload_skinned_mesh(
            &device,
            &[
                row([-HALF, -HALF, 0.0]),
                row([HALF, -HALF, 0.0]),
                row([0.0, HALF, 0.0]),
            ],
            &[0, 1, 2],
        )
        .expect("triangle valid");
        let palette_bytes =
            crate::skinning::joint_palette_bytes(&[glam::Mat4::IDENTITY]).expect("fits");
        assert_eq!(palette_bytes.len(), PALETTE_BYTE_SIZE);
        let handles = renderer.upload_skin_palettes(&device, &queue, &[palette_bytes]);
        assert_eq!(handles, vec![PaletteHandle::from_raw(0)]);
        // Identity view-projection: clip = world, depth 0 < clear 1.
        renderer.set_camera(
            &queue,
            &[
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            [0.0, 0.0, 0.0],
        );
        // One shadowed light so the skinned depth pre-pass draws.
        renderer.set_lights_full(
            &queue,
            [0.1, 0.1, 0.15],
            1.0,
            1.0,
            &[ornis_assets::scene::LightDesc::Directional {
                direction: ornis_core::units::UnitVec3::normalize(glam::Vec3::new(0.2, 1.0, 0.3))
                    .expect("non-zero direction"),
                intensity: 1.2,
                color: [1.0, 1.0, 1.0],
                shadow: ShadowCast::Enabled,
            }],
        );
        let g = GbufferTargets {
            albedo: &renderer.gbuffer.albedo_view,
            normal: &renderer.gbuffer.normal_view,
            material_id: &renderer.gbuffer.material_id_view,
            world_position: &renderer.gbuffer.world_position_view,
            material_params: &renderer.gbuffer.material_params_view,
            depth: &renderer.gbuffer.depth_view,
            motion: None,
            previous_depth: None,
        };
        let instance = InstanceData {
            model_matrix: glam::Mat4::IDENTITY,
            normal_matrix: glam::Mat4::IDENTITY,
            material_index: MaterialIdx::from_raw(0),
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("skinned probe encoder"),
        });
        renderer.render_skinned_entry(
            &device,
            &queue,
            &mut encoder,
            &g,
            &mesh,
            &instance,
            handles[0],
        );
        renderer.render_skinned_shadows(&device, &mut encoder, &mesh, handles[0]);
        // Stale handle: exact no-op, never an out-of-bounds bind.
        renderer.render_skinned_entry(
            &device,
            &queue,
            &mut encoder,
            &g,
            &mesh,
            &instance,
            PaletteHandle::from_raw(99),
        );
        renderer.render_skinned_shadows(&device, &mut encoder, &mesh, PaletteHandle::from_raw(99));
        queue.submit(std::iter::once(encoder.finish()));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
    }
}
