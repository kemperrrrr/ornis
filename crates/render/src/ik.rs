//! GPU IK → FK → joint palette on the render path (issue #381).
//!
//! The CPU reference is [`ornis_animation`]'s `apply_ik_stack` →
//! `compose_model_matrices` → `skinning_matrices`: the sample stage solves IK
//! into [`JointPose`](ornis_animation::JointPose) and the extraction turns that pose into palette bytes.
//! This module stages the *pre-IK* pose instead and runs the compute pass
//! `ornis-gpu-ik` writes: `IK → FK → SkinJoint` straight into the palette
//! storage slot the skinned vertex stage reads at binding 3.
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
    IK_BASE_PULL_WORDS, IK_EFFECTOR_WORDS, IK_JOINT_LOCAL_WORDS, IK_ROOT_META_WORDS,
    IK_SKELETON_JOINT_WORDS,
};
use wgpu::util::DeviceExt as _;

use crate::skinning::PaletteHandle;

/// Entry point of the translated IK kernel (`ornis-gpu-ik`).
pub const IK_ENTRY: &str = "cs_main";

/// Words per palette slot (16 KiB), the stride of [`PaletteHandle`].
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

const _: () = {
    // The record widths come from the animation contract; the kernel crate
    // repeats them in its own layout module and the parity test compares the
    // two WGSL-visible sides.
    assert!(IK_JOINT_LOCAL_WORDS == 12);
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
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IkEntry {
    /// Per-root dispatch records ([`IK_ROOT_META_WORDS`] words each).
    pub roots: Vec<u32>,
    /// Pre-IK local pose records ([`IK_JOINT_LOCAL_WORDS`] words each).
    pub locals: Vec<u32>,
    /// Skeleton topology records ([`IK_SKELETON_JOINT_WORDS`] words each).
    pub skeleton: Vec<u32>,
    /// Packed effector records ([`IK_EFFECTOR_WORDS`] words each).
    pub effectors: Vec<u32>,
    /// Solver scratch words the records address.
    pub scratch_words: u32,
    /// Number of root records (the dispatch size).
    pub root_count: u32,
}

/// Uploaded GPU buffers of one entry's IK pass.
pub struct IkDraw {
    /// Root records.
    pub roots: wgpu::Buffer,
    /// Pre-IK local pose.
    pub locals: wgpu::Buffer,
    /// Skeleton topology.
    pub skeleton: wgpu::Buffer,
    /// Packed effectors.
    pub effectors: wgpu::Buffer,
    /// Solver scratch (read-write).
    pub scratch: wgpu::Buffer,
    /// Root records to dispatch.
    pub root_count: u32,
    /// Palette slot this entry writes.
    pub slot: u32,
    /// Previous frame's palette slot of the same entity, when it had one:
    /// the motion-vector history copy `(previous, current)`.
    ///
    /// The palette lives only on the GPU, so the previous bytes are copied
    /// from the history buffer instead of being rebuilt on the host; a
    /// first-seen entity has no previous slot and its motion stays invalid.
    pub history: Option<(u32, u32)>,
}

/// Uploads one [`IkEntry`] into fresh storage buffers, patching the palette
/// slot of every root record to `handle`.
///
/// One allocation set per entry per frame: the local pose changes every
/// frame, and the static blocks are small next to the palette slot they
/// feed. A per-entity buffer cache can amortize them later without changing
/// the shader contract.
pub fn stage_ik_draw(
    device: &wgpu::Device,
    entry: &IkEntry,
    handle: PaletteHandle,
    history: Option<(u32, u32)>,
) -> IkDraw {
    let mut roots = entry.roots.clone();
    if let Some(slot) = roots.get_mut(META_PALETTE_SLOT as usize) {
        *slot = handle.get();
    }
    let upload = |label: &str, words: &[u32]| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(words),
            usage: wgpu::BufferUsages::STORAGE,
        })
    };
    IkDraw {
        roots: upload("ik root records", &roots),
        locals: upload("ik local pose", &entry.locals),
        skeleton: upload("ik skeleton topology", &entry.skeleton),
        effectors: upload("ik effectors", &entry.effectors),
        scratch: device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ik solver scratch"),
            size: u64::from(entry.scratch_words) * WORD_BYTES,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        }),
        root_count: entry.root_count,
        slot: handle.get(),
        history,
    }
}

/// Storage-buffer binding type of the pass.
fn storage(read_only: bool) -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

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
                    resource: draw.roots.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: LOCALS_BINDING,
                    resource: draw.locals.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: SKELETON_BINDING,
                    resource: draw.skeleton.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: EFFECTORS_BINDING,
                    resource: draw.effectors.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: SCRATCH_BINDING,
                    resource: draw.scratch.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: PALETTES_BINDING,
                    resource: palette.as_entire_binding(),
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
