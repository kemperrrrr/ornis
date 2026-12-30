//! GPU clip / layer / tree sample pre-pass (issue #636).
//!
//! One dispatch writes the pre-IK locals and `anim_rotations` of every
//! admitted root. The IK pass then reads those locals; the host never
//! uploads a pose for an admitted root.

#[cfg(not(target_arch = "wasm32"))]
use ornis_animation::SampleGpuReady;
use ornis_animation::{SAMPLE_ROOT_WORDS, SampleScene};
#[cfg(not(target_arch = "wasm32"))]
use ornis_core::{Entity, SmartStore};

/// Device `anim_rotations` of one admitted root, published after the sample
/// buffers are staged. The GPU ABA chain copies these quaternions into its
/// drive lanes; the host never reads them back.
#[derive(Debug, Clone)]
pub struct SampleAnimSource {
    /// Concatenated sample anim buffer (`COPY_SRC`).
    pub source: wgpu::Buffer,
    /// First joint of this root in [`Self::source`].
    pub joint_offset: u32,
    /// Joint count of this root.
    pub joints: u32,
}

/// Publishes [`SampleAnimSource`] and [`SampleGpuReady`] for every staged
/// root, and drops markers of roots that left the sample scene.
///
/// Native-only at the store: wgpu handles are `!Send` on wasm, same as
/// [`crate::ik::RagdollPoseSource`].
#[cfg(not(target_arch = "wasm32"))]
pub fn publish_sample_anim(store: &SmartStore, buffers: Option<&SampleBuffers>) {
    let live: Vec<Entity> = buffers
        .map(|buffers| buffers.slices.iter().map(|slice| slice.root).collect())
        .unwrap_or_default();
    if let Some(mut sources) = store.write_lane::<SampleAnimSource>() {
        let stale: Vec<Entity> = sources
            .entities
            .iter()
            .copied()
            .filter(|root| !live.contains(root))
            .collect();
        for root in stale {
            sources.remove(root);
        }
    }
    if let Some(mut ready) = store.write_lane::<SampleGpuReady>() {
        let stale: Vec<Entity> = ready
            .entities
            .iter()
            .copied()
            .filter(|root| !live.contains(root))
            .collect();
        for root in stale {
            ready.remove(root);
        }
    }
    let Some(buffers) = buffers else {
        return;
    };
    let Some(mut sources) = store.write_lane::<SampleAnimSource>() else {
        return;
    };
    let Some(mut ready) = store.write_lane::<SampleGpuReady>() else {
        return;
    };
    for slice in &buffers.slices {
        sources.insert(
            slice.root,
            SampleAnimSource {
                source: buffers.anim.clone(),
                joint_offset: slice.joint_offset,
                joints: slice.joints,
            },
        );
        ready.insert(slice.root, SampleGpuReady);
    }
}

/// Entry point of the translated sample kernel (`ornis-gpu-sample`).
pub const SAMPLE_ENTRY: &str = "cs_main";

/// Invocations per workgroup: the kernel's `@workgroup_size(64)`.
const WORKGROUP: u32 = 64;
/// Bytes per storage word.
const WORD_BYTES: u64 = 4;
/// Binding: root playback records.
const BIND_ROOTS: u32 = 0;
/// Binding: flattened clip library.
const BIND_LIBRARY: u32 = 1;
/// Binding: kernel scratch.
const BIND_SCRATCH: u32 = 2;
/// Binding: pre-IK locals.
const BIND_LOCALS: u32 = 3;
/// Binding: `anim_rotations`.
const BIND_ANIM: u32 = 4;

/// The translated sample compute module (checked in, `--check`ed in CI).
pub fn wgsl_source() -> String {
    ornis_render_shaders::SAMPLE_GENERATED_WGSL.to_string()
}

/// Uploaded buffers of one sample dispatch.
#[derive(Clone)]
pub struct SampleBuffers {
    /// Root playback records.
    pub roots: wgpu::Buffer,
    /// Flattened library.
    pub library: wgpu::Buffer,
    /// Kernel scratch.
    pub scratch: wgpu::Buffer,
    /// Pre-IK locals the IK pass reads.
    pub locals: wgpu::Buffer,
    /// Pre-blend `anim_rotations`.
    pub anim: wgpu::Buffer,
    /// Root count (dispatch size).
    pub root_count: u32,
    /// Per-root output slices, in dispatch order.
    pub slices: Vec<ornis_animation::SampleRootSlice>,
}

/// The sample compute pass: pipeline plus bind-group layout.
pub struct SampleCompute {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

impl SampleCompute {
    /// Builds the pipeline and bind-group layout (one call per device).
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("clip sample pre-pass"),
            source: wgpu::ShaderSource::Wgsl(wgsl_source().into()),
        });
        // qual:allow(dry, fragment) reason: "wgpu bind-group layout setup matches the other compute passes; the bindings are this pass's own"
        let entry = |binding, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("clip sample pre-pass layout"),
            entries: &[
                entry(BIND_ROOTS, true),
                entry(BIND_LIBRARY, true),
                entry(BIND_SCRATCH, false),
                entry(BIND_LOCALS, false),
                entry(BIND_ANIM, false),
            ],
        });
        // qual:allow(dry, fragment) reason: "wgpu pipeline layout setup matches the other compute passes"
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("clip sample pre-pass pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("clip sample pre-pass"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(SAMPLE_ENTRY),
            compilation_options: Default::default(),
            cache: None,
        });
        Self { pipeline, layout }
    }

    /// Uploads `scene` and returns the buffers the dispatch writes.
    pub fn upload(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scene: &SampleScene,
    ) -> Option<SampleBuffers> {
        if scene.roots.is_empty() {
            return None;
        }
        let roots = upload_words(device, queue, "sample roots", &scene.roots, false);
        let library = upload_words(device, queue, "sample library", &scene.library, false);
        let scratch = empty_words(device, "sample scratch", scene.scratch_words.max(1), true);
        let locals = empty_words(device, "sample locals", scene.locals_words.max(1), true);
        let anim = empty_words(
            device,
            "sample anim rotations",
            scene.anim_words.max(1),
            true,
        );
        Some(SampleBuffers {
            roots,
            library,
            scratch,
            locals,
            anim,
            root_count: (scene.roots.len() as u32) / SAMPLE_ROOT_WORDS,
            slices: scene.slices.clone(),
        })
    }

    /// Records the sample dispatch.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffers: &SampleBuffers,
    ) {
        if buffers.root_count == 0 {
            return;
        }
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("clip sample pre-pass bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: BIND_ROOTS,
                    resource: buffers.roots.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BIND_LIBRARY,
                    resource: buffers.library.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BIND_SCRATCH,
                    resource: buffers.scratch.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BIND_LOCALS,
                    resource: buffers.locals.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: BIND_ANIM,
                    resource: buffers.anim.as_entire_binding(),
                },
            ],
        });
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("clip sample pre-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(buffers.root_count.div_ceil(WORKGROUP), 1, 1);
    }
}

fn upload_words(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    words: &[u32],
    readback: bool,
) -> wgpu::Buffer {
    let buffer = empty_words(device, label, words.len().max(1) as u32, readback);
    if !words.is_empty() {
        queue.write_buffer(&buffer, 0, bytemuck::cast_slice(words));
    }
    buffer
}

fn empty_words(device: &wgpu::Device, label: &str, words: u32, readback: bool) -> wgpu::Buffer {
    let mut usage =
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
    if readback {
        usage |= wgpu::BufferUsages::COPY_SRC;
    }
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: u64::from(words) * WORD_BYTES,
        usage,
        mapped_at_creation: false,
    })
}
