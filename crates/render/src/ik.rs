//! GPU IK → FK → joint palette on the render path (issue #381).
//!
//! The CPU reference is [`ornis_animation`]'s `apply_ik_stack` →
//! `compose_model_matrices` → `skinning_matrices`: the sample stage solves IK
//! into [`JointPose`](ornis_animation::JointPose) and the extraction turns that pose into palette bytes.
//! This module stages the *pre-IK* pose instead and runs the compute pass
//! `ornis-gpu-ik` writes: `IK → FK → SkinJoint` straight into the palette
//! storage slot the skinned vertex stage reads at binding 3. An active
//! ragdoll is blended between IK and FK when the root opts into
//! [`RagdollCompute::Gpu`](ornis_animation::RagdollCompute): its physical
//! pose is uploaded, never read back.
//!
//! # What runs where
//!
//! [`IkEntry`](crate::ik::IkEntry) is extraction data: the packed word blocks of one root (see
//! `ornis_animation`'s `ik_gpu` records) built only when
//! [`IkGpuRequest::admit`](ornis_animation::IkGpuRequest::admit) accepts the
//! root. [`IkDraw`](crate::ik::IkDraw) owns the uploaded GPU buffers, and [`IkCompute`](crate::ik::IkCompute) is the
//! pipeline: one invocation per root record, recorded by
//! [`Renderer3D::render_custom_prepasses`](crate::renderer::Renderer3D::render_custom_prepasses)
//! before the shadow and g-buffer passes that read the palette.
//!
//! # Fallback
//!
//! Any failed admission or staging keeps the whole entry on the CPU path
//! (pre-skinned rows plus a palette built from `JointPose`) — never a partial
//! GPU result. The extraction decides, this module only stages what it was
//! given.

use ornis_animation::{
    IK_BASE_PULL_WORDS, IK_EFFECTOR_WORDS, IK_JOINT_LOCAL_WORDS, IK_RAGDOLL_JOINT_WORDS,
    IK_ROOT_META_WORDS, IK_SKELETON_JOINT_WORDS,
};

/// Entry point of the translated IK kernel (`ornis-gpu-ik`).
pub const IK_ENTRY: &str = "cs_main";

/// Words per palette slot (16 KiB), the stride of [`PaletteHandle`](crate::skinning::PaletteHandle).
// qual:api reason: the palette slot geometry is the contract shared with the kernel and the upload bytes
pub const PALETTE_SLOT_WORDS: u32 = 4096;
/// Words per palette joint: skin matrix then normal matrix.
// qual:api reason: the per-joint stride is the contract shared with the kernel
pub const PALETTE_JOINT_WORDS: u32 = 32;
/// Words of solver scratch per joint.
pub const SCRATCH_JOINT_WORDS: u32 = 36;
/// Words of solver scratch appended per root (the two-bone aim).
pub const SCRATCH_AIM_WORDS: u32 = 16;

/// Invocations per workgroup: the kernel's `@workgroup_size(64)`.
const WORKGROUP: u32 = 64;

/// Bytes per storage word.
const WORD_BYTES: u64 = 4;

/// Word of the palette slot inside a root record (`IkRootMeta::palette_slot`).
pub const META_PALETTE_SLOT: u32 = 22;

/// Bind-group bindings, matching the translated module.
const ROOTS_BINDING: u32 = 0;
const LOCALS_BINDING: u32 = 1;
const SKELETON_BINDING: u32 = 2;
const EFFECTORS_BINDING: u32 = 3;
const SCRATCH_BINDING: u32 = 4;
const PALETTES_BINDING: u32 = 5;
const SLOTS_BINDING: u32 = 6;
const RAGDOLL_BINDING: u32 = 7;

/// Word of the palette slot list offset inside a root record
/// (`IkRootMeta::slot_list_offset`).
pub const META_SLOT_LIST_OFFSET: u32 = 26;
/// Word of the palette slot count inside a root record
/// (`IkRootMeta::slot_count`).
pub const META_SLOT_COUNT: u32 = 27;
/// Word of the ragdoll blend flag inside a root record
/// (`IkRootMeta::ragdoll_enabled`).
pub const META_RAGDOLL_ENABLED: u32 = 28;

const _: () = {
    // The record widths come from the animation contract; the kernel crate
    // repeats them in its own layout module and the parity test compares the
    // two WGSL-visible sides.
    assert!(IK_JOINT_LOCAL_WORDS == 12);
    assert!(IK_RAGDOLL_JOINT_WORDS == 12);
    assert!(IK_EFFECTOR_WORDS == 16);
    assert!(IK_SKELETON_JOINT_WORDS == 20);
    assert!(IK_ROOT_META_WORDS == 32);
    assert!(IK_BASE_PULL_WORDS == 4);
};

/// The translated IK compute module (checked in, `--check`ed in CI).
pub fn wgsl_source() -> String {
    include_str!("shaders/ik_generated.wgsl").to_string()
}

/// One root's packed GPU-IK inputs, staged by the extraction.
///
/// Word layouts are the records of `ornis_animation::ik_gpu`; every block
/// is concatenated in root order and addressed by the offsets in its
/// [`IkRootMeta`](ornis_animation::IkRootMeta) record.
#[derive(Debug, Clone, PartialEq)]
pub struct IkEntry {
    /// Per-root dispatch records ([`IK_ROOT_META_WORDS`] words each).
    pub roots: Vec<u32>,
    /// Pre-IK local pose records ([`IK_JOINT_LOCAL_WORDS`] words each).
    pub locals: Vec<u32>,
    /// Skeleton topology records ([`IK_SKELETON_JOINT_WORDS`] words each).
    pub skeleton: Vec<u32>,
    /// Packed effector records ([`IK_EFFECTOR_WORDS`] words each).
    pub effectors: Vec<u32>,
    /// Ragdoll blend records ([`IK_RAGDOLL_JOINT_WORDS`](ornis_animation::IK_RAGDOLL_JOINT_WORDS)
    /// words each, indexed by joint): staged only when the root opts into
    /// [`RagdollCompute::Gpu`](ornis_animation::RagdollCompute) and the blend
    /// is packable. Empty otherwise; the root record's
    /// [`META_RAGDOLL_ENABLED`] flag then stays `0`.
    pub ragdoll: Vec<u32>,
    /// Solver scratch words the records address.
    pub scratch_words: u32,
    /// Number of root records (the dispatch size).
    pub root_count: u32,
    /// Skeleton root the record belongs to: the per-root buffer cache key and
    /// the grouping identity across a root's meshes.
    pub root: ornis_core::Entity,
}

impl Default for IkEntry {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            locals: Vec::new(),
            skeleton: Vec::new(),
            effectors: Vec::new(),
            ragdoll: Vec::new(),
            scratch_words: 0,
            root_count: 0,
            root: ornis_core::Entity::new(0),
        }
    }
}

/// GPU storage buffers of one root, kept across frames and rewritten in
/// place: the local pose changes every frame, the allocations should not.
pub struct IkBuffers {
    roots: wgpu::Buffer,
    locals: wgpu::Buffer,
    skeleton: wgpu::Buffer,
    effectors: wgpu::Buffer,
    scratch: wgpu::Buffer,
    slots: wgpu::Buffer,
    ragdoll: wgpu::Buffer,
}

impl IkBuffers {
    /// Smallest allocation of the data buffers, so a tiny skeleton never asks
    /// for a zero-sized buffer (wgpu rejects those). The roots binding is the
    /// exception: its length is the dispatch count (`arrayLength / meta`), so
    /// it must be exactly the record block.
    const MIN_BYTES: u64 = 256;

    /// Set sized for `bytes` (roots exact, the rest at least the minimum).
    fn with_sizes(device: &wgpu::Device, bytes: &[u64; 7]) -> Self {
        let buffer = |label: &str, size: u64| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Self {
            roots: buffer("ik root records", bytes[0]),
            locals: buffer("ik local pose", bytes[1].max(Self::MIN_BYTES)),
            skeleton: buffer("ik skeleton topology", bytes[2].max(Self::MIN_BYTES)),
            effectors: buffer("ik effectors", bytes[3].max(Self::MIN_BYTES)),
            scratch: buffer("ik solver scratch", bytes[4].max(Self::MIN_BYTES)),
            slots: buffer("ik palette slots", bytes[5].max(Self::MIN_BYTES)),
            ragdoll: buffer("ik ragdoll blend", bytes[6].max(Self::MIN_BYTES)),
        }
    }

    /// Whether every buffer is big enough for `bytes` and the roots binding is
    /// exactly `bytes[0]` (a larger one would inflate the root count).
    fn fits(&self, bytes: &[u64; 7]) -> bool {
        self.roots.size() == bytes[0]
            && self.locals.size() >= bytes[1]
            && self.skeleton.size() >= bytes[2]
            && self.effectors.size() >= bytes[3]
            && self.scratch.size() >= bytes[4]
            && self.slots.size() >= bytes[5]
            && self.ragdoll.size() >= bytes[6]
    }
}

/// Per-root buffer cache of the IK pre-pass: one [`IkBuffers`] per skeleton
/// root, reused while the frame's data fits.
#[derive(Default)]
pub struct IkBufferCache(
    std::collections::HashMap<ornis_core::Entity, crate::ik::Shared<IkBuffers>>,
);

impl IkBufferCache {
    /// Stages one root group: patches the record's slot list, uploads the
    /// words into the root's cached buffers (recreating them on growth) and
    /// returns the draw record.
    pub fn stage(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entry: &IkEntry,
        slots: &[u32],
        history: Vec<(u32, u32)>,
    ) -> IkDraw {
        let mut roots = entry.roots.clone();
        if let Some(first) = slots.first() {
            // The slot list lives in its own binding, so its offset is zero.
            if let Some(count) = roots.get_mut(META_SLOT_COUNT as usize) {
                *count = slots.len() as u32;
            }
            if let Some(offset) = roots.get_mut(META_SLOT_LIST_OFFSET as usize) {
                *offset = 0;
            }
            if let Some(slot) = roots.get_mut(META_PALETTE_SLOT as usize) {
                *slot = *first;
            }
        }
        let bytes = [
            (roots.len() as u64) * WORD_BYTES,
            (entry.locals.len() as u64) * WORD_BYTES,
            (entry.skeleton.len() as u64) * WORD_BYTES,
            (entry.effectors.len() as u64) * WORD_BYTES,
            (entry.scratch_words as u64) * WORD_BYTES,
            (slots.len() as u64) * WORD_BYTES,
            (entry.ragdoll.len() as u64) * WORD_BYTES,
        ];
        let buffers = self
            .0
            .entry(entry.root)
            .or_insert_with(|| crate::ik::Shared::new(IkBuffers::with_sizes(device, &bytes)));
        if !buffers.fits(&bytes) {
            *buffers = crate::ik::Shared::new(IkBuffers::with_sizes(device, &bytes));
        }
        let buffers = crate::ik::Shared::clone(buffers);
        // An empty block (an effector-less stack) has nothing to upload;
        // `write_buffer` rejects empty data.
        let write = |buffer: &wgpu::Buffer, words: &[u32]| {
            if !words.is_empty() {
                queue.write_buffer(buffer, 0, bytemuck::cast_slice(words));
            }
        };
        write(&buffers.roots, &roots);
        write(&buffers.locals, &entry.locals);
        write(&buffers.skeleton, &entry.skeleton);
        write(&buffers.effectors, &entry.effectors);
        write(&buffers.slots, slots);
        write(&buffers.ragdoll, &entry.ragdoll);
        IkDraw {
            buffers,
            root_count: entry.root_count,
            palette_slots: slots.to_vec(),
            history,
        }
    }
}

/// Uploaded GPU buffers of one entry's IK pass.
pub struct IkDraw {
    /// The root's cached buffers.
    pub buffers: Shared<IkBuffers>,
    /// Root records to dispatch.
    pub root_count: u32,
    /// Palette slots the solve writes, in slot order.
    pub palette_slots: Vec<u32>,
    /// Motion-vector history copies `(previous, current)` per slot: the
    /// palette lives only on the GPU, so the previous bytes come from the
    /// history buffer instead of a host rebuild. A first-seen slot has no
    /// entry and its motion stays invalid.
    pub history: Vec<(u32, u32)>,
}

/// Storage-buffer binding type of the pass.
fn storage(read_only: bool) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

/// Shared ownership of a staged record: `Arc` on native (the frame can record
/// passes in parallel), `Rc` on wasm (one thread there, and wgpu handles are
/// not `Send`/`Sync`, which only trips `arc_with_non_send_sync`).
#[cfg(not(target_arch = "wasm32"))]
pub type Shared<T> = std::sync::Arc<T>;
/// Single-threaded twin of the native `Arc` alias (wasm: one render thread).
#[cfg(target_arch = "wasm32")]
pub type Shared<T> = std::rc::Rc<T>;

/// The IK compute pass: pipeline plus bind-group layout.
pub struct IkCompute {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl IkCompute {
    /// Builds the pipeline and bind-group layout (one call per device).
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ik pre-pass"),
            source: wgpu::ShaderSource::Wgsl(wgsl_source().into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ik pre-pass layout"),
            entries: &[
                entry(ROOTS_BINDING, storage(true)),
                entry(LOCALS_BINDING, storage(true)),
                entry(SKELETON_BINDING, storage(true)),
                entry(EFFECTORS_BINDING, storage(true)),
                entry(SCRATCH_BINDING, storage(false)),
                entry(PALETTES_BINDING, storage(false)),
                entry(SLOTS_BINDING, storage(true)),
                entry(RAGDOLL_BINDING, storage(true)),
            ],
        });
        // qual:allow(dry, fragment) reason: "the pipeline-layout bootstrap is the same wgpu sequence every compute pass needs; sharing it across modules would couple unrelated passes"
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ik pre-pass pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("ik pre-pass"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(IK_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    /// Records the pass for one entry: the compute reads the staged inputs
    /// and writes the palette slots its root records name.
    ///
    /// `palette` is the shared palette storage buffer the skinned vertex
    /// stage also binds; the pass must be recorded before any pass draws the
    /// entries it feeds. A zero root count records nothing.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        draw: &IkDraw,
        palette: &wgpu::Buffer,
    ) {
        if draw.root_count == 0 {
            return;
        }
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ik pre-pass bind group"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: ROOTS_BINDING,
                    resource: draw.buffers.roots.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: LOCALS_BINDING,
                    resource: draw.buffers.locals.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: SKELETON_BINDING,
                    resource: draw.buffers.skeleton.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: EFFECTORS_BINDING,
                    resource: draw.buffers.effectors.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: SCRATCH_BINDING,
                    resource: draw.buffers.scratch.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: PALETTES_BINDING,
                    resource: palette.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: SLOTS_BINDING,
                    resource: draw.buffers.slots.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: RAGDOLL_BINDING,
                    resource: draw.buffers.ragdoll.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(draw.root_count.div_ceil(WORKGROUP), 1, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skinning::{PALETTE_BYTE_SIZE, SkinJoint};

    fn assert_valid_wgsl(name: &str, source: &str) {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name} must parse: {e}"));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
    }

    #[test]
    fn the_kernel_validates_with_naga() {
        assert_valid_wgsl("ik", &wgsl_source());
    }

    #[test]
    fn the_module_declares_every_binding() {
        use crate::shaders::declared_bindings;
        let module = naga::front::wgsl::parse_str(&wgsl_source()).expect("ik module");
        let bindings = declared_bindings(&module);
        for binding in [
            ROOTS_BINDING,
            LOCALS_BINDING,
            SKELETON_BINDING,
            EFFECTORS_BINDING,
            SCRATCH_BINDING,
            PALETTES_BINDING,
            SLOTS_BINDING,
            RAGDOLL_BINDING,
        ] {
            assert!(
                bindings.contains(&(0, binding)),
                "missing binding {binding}"
            );
        }
        assert!(wgsl_source().contains(&format!("fn {IK_ENTRY}(")));
    }

    #[test]
    // qual:allow(test_quality, no_sut) reason: "the constants are the subject: the test asserts the documented palette geometry"
    fn palette_words_match_the_skin_joint_layout() {
        // The kernel writes one `SkinJoint` per joint: matrix then normal
        // matrix, 32 words, 128 joints per 16 KiB slot.
        assert_eq!(
            PALETTE_JOINT_WORDS * 4,
            std::mem::size_of::<SkinJoint>() as u32
        );
        assert_eq!(PALETTE_SLOT_WORDS * 4, PALETTE_BYTE_SIZE as u32);
        assert_eq!(PALETTE_JOINT_WORDS * 128, PALETTE_SLOT_WORDS);
        // The scratch stride holds the working local, the FK frame, the model
        // matrix and (per root) the aim.
        const { assert!(SCRATCH_JOINT_WORDS >= 20 + 16) };
        const { assert!(SCRATCH_AIM_WORDS >= 16) };
    }
}
