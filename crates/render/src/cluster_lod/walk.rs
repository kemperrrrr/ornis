//! The walk's pipelines: per depth of the hierarchy, a one-invocation
//! sizing of the pass's dispatch, then one invocation per queued pair of
//! an instance and a node (see the parent module).

use wgpu::util::DeviceExt as _;

use super::gpu::{storage_entry, uniform_entry};
use super::{
    ClusterLodError, ClusterLodParams, DISPATCH_BYTES, DagWalkPass, DagWalkPlan,
    cluster_lod_check_buffers, cluster_lod_output_bytes, dag_walk_check_buffers, dag_walk_plan,
    dag_walk_queue_bytes,
};

/// Generated from `crates/gpu-cluster-lod` (`cs_main_dag_walk`) by
/// `cargo xtask build-shaders`; CI checks it for drift.
const WALK_WGSL: &str = include_str!("walk_generated.wgsl");

/// Generated from `crates/gpu-cluster-lod` (`cs_main_dag_walk_args`).
const ARGS_WGSL: &str = include_str!("walk_args_generated.wgsl");

/// The walk entry point.
const WALK_ENTRY: &str = "cs_main_dag_walk";
/// The sizing entry point.
const ARGS_ENTRY: &str = "cs_main_dag_walk_args";

/// Binding of the pass record.
const PARAMS_BINDING: u32 = 0;
/// Binding of the `PerObject` records.
const OBJECTS_BINDING: u32 = 1;
/// Binding of the LOD records.
const LODS_BINDING: u32 = 2;
/// Binding of the node records.
const NODES_BINDING: u32 = 3;
/// Binding of the tree.
const TREE_BINDING: u32 = 4;
/// Binding of the queue.
const QUEUE_BINDING: u32 = 5;
/// Binding of the counts.
const COUNTS_BINDING: u32 = 6;
/// Binding of the output.
const OUT_BINDING: u32 = 7;
/// Binding of the dispatch records (the sizing entry).
const DISPATCH_BINDING: u32 = 8;

/// What one walk reads: the instances, the DAG's records and its
/// hierarchy ([`GpuBvh`](ornis_assets::cluster_dag::GpuBvh)).
#[derive(Debug, Clone, Copy)]
pub struct DagWalkInput<'a> {
    /// The `PerObject` records of the instances.
    pub objects: &'a wgpu::Buffer,
    /// The LOD records (`ClusterDag::gpu_lods`), the mesh's from
    /// `first_cluster` on.
    pub lods: &'a wgpu::Buffer,
    /// The node records (`GpuBvh::nodes`).
    pub nodes: &'a wgpu::Buffer,
    /// The tree (`GpuBvh::tree`).
    pub tree: &'a wgpu::Buffer,
    /// The nodes per depth (`GpuBvh::widths`): one pass each.
    pub widths: &'a [u32],
}

/// What one walk wrote.
#[derive(Debug)]
pub struct DagWalkOutput {
    /// The drawn pairs, as [`ClusterLodSelect`](super::ClusterLodSelect)
    /// writes them: word `instance · clusters + cluster` is `1` when the
    /// pair is drawn (`STORAGE | COPY_SRC`).
    pub drawn: wgpu::Buffer,
    /// The entries of each pass, word `depth` (one more word than passes,
    /// left `0`): the nodes the walk tested, all instances together
    /// (`STORAGE | COPY_SRC`).
    pub counts: wgpu::Buffer,
}

/// The bind group layout of the walk entry.
fn walk_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("dag walk layout"),
        entries: &[
            uniform_entry(PARAMS_BINDING, std::mem::size_of::<DagWalkPass>() as u64),
            storage_entry(OBJECTS_BINDING, false),
            storage_entry(LODS_BINDING, false),
            storage_entry(NODES_BINDING, false),
            storage_entry(TREE_BINDING, false),
            storage_entry(QUEUE_BINDING, true),
            storage_entry(COUNTS_BINDING, true),
            storage_entry(OUT_BINDING, true),
        ],
    })
}

/// The bind group layout of the sizing entry.
fn args_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("dag walk args layout"),
        entries: &[
            uniform_entry(PARAMS_BINDING, std::mem::size_of::<DagWalkPass>() as u64),
            storage_entry(COUNTS_BINDING, false),
            storage_entry(DISPATCH_BINDING, true),
        ],
    })
}

/// The compute pipeline of `entry` in the WGSL `source` over `layout`.
fn pipeline(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    source: &'static str,
    entry: &'static str,
) -> wgpu::ComputePipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(entry),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout),
        module: &module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    })
}

/// A bind group of `layout` over `buffers`, one per binding.
fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffers: &[(u32, &wgpu::Buffer)],
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry<'_>> = buffers
        .iter()
        .map(|&(binding, buffer)| wgpu::BindGroupEntry {
            binding,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("dag walk group"),
        layout,
        entries: &entries,
    })
}

/// Everything one walk binds besides its pass records.
#[derive(Clone, Copy)]
struct Bound<'a> {
    /// What the walk reads.
    input: DagWalkInput<'a>,
    /// What it writes.
    output: &'a DagWalkOutput,
    /// Its queue and dispatch records.
    scratch: &'a Scratch,
}

/// The buffers one walk writes besides its output.
struct Scratch {
    /// The two queue regions, the first seeded.
    queue: wgpu::Buffer,
    /// One dispatch record per pass.
    dispatch: wgpu::Buffer,
}

/// The walk's pipelines and their bind group layouts.
#[derive(Debug)]
pub struct ClusterDagWalk {
    /// The `cs_main_dag_walk` pipeline.
    walk: wgpu::ComputePipeline,
    /// The `cs_main_dag_walk_args` pipeline.
    args: wgpu::ComputePipeline,
    /// The walk entry's bind group layout.
    walk_layout: wgpu::BindGroupLayout,
    /// The sizing entry's bind group layout.
    args_layout: wgpu::BindGroupLayout,
    /// The device's workgroups per dimension.
    limit: u32,
    /// The device's largest storage binding, in bytes.
    max_bytes: u64,
}

impl ClusterDagWalk {
    /// Builds the pipelines on `device`.
    // qual:api — the GPU walk of #385; the meshlet culling binds it in the next step, the device gate runs it now.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let walk_layout = walk_layout(device);
        let args_layout = args_layout(device);
        let limits = device.limits();
        Self {
            walk: pipeline(device, &walk_layout, WALK_WGSL, WALK_ENTRY),
            args: pipeline(device, &args_layout, ARGS_WGSL, ARGS_ENTRY),
            walk_layout,
            args_layout,
            limit: limits.max_compute_workgroups_per_dimension,
            max_bytes: u64::from(limits.max_storage_buffer_binding_size),
        }
    }

    /// Records the walk of `params` over `input` into `encoder` (one
    /// compute pass, two dispatches per depth) and returns what it writes
    /// ([`DagWalkOutput`]): the pairs [`ClusterLodSelect`](super::ClusterLodSelect)
    /// draws for the same `params`, but for rounding.
    ///
    /// # Errors
    ///
    /// [`ClusterLodError`] when the queue or a dispatch exceeds the device
    /// or a buffer is short; nothing is recorded then.
    // qual:api — the GPU walk of #385; the meshlet culling records it in the next step, the device gate runs it now.
    pub fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        input: DagWalkInput<'_>,
        params: &ClusterLodParams,
    ) -> Result<DagWalkOutput, ClusterLodError> {
        let plan = dag_walk_plan(params, input.widths, self.limit, self.max_bytes)?;
        cluster_lod_check_buffers(params, (input.objects.size(), input.lods.size()))?;
        let nodes: u64 = input.widths.iter().map(|&width| u64::from(width)).sum();
        dag_walk_check_buffers(nodes, (input.nodes.size(), input.tree.size()))?;
        let output = walk_output(device, params, input.widths);
        if plan.room == 0 || params.clusters == 0 {
            // Nothing to walk: the zeroed output skips every pair, and an
            // empty binding would not validate.
            return Ok(output);
        }
        let scratch = scratch(device, params.instances, plan, input.widths);
        let bound = Bound {
            input,
            output: &output,
            scratch: &scratch,
        };
        let passes: Vec<(wgpu::BindGroup, wgpu::BindGroup)> = (0..)
            .zip(input.widths)
            .map(|(depth, _)| self.pass_groups(device, bound, walk_pass(params, plan, depth)))
            .collect();
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("dag walk"),
            timestamp_writes: None,
        });
        for ((args, walk), at) in passes
            .iter()
            .zip((0_u64..).step_by(DISPATCH_BYTES as usize))
        {
            pass.set_pipeline(&self.args);
            pass.set_bind_group(0, args, &[]);
            pass.dispatch_workgroups(1, 1, 1);
            pass.set_pipeline(&self.walk);
            pass.set_bind_group(0, walk, &[]);
            pass.dispatch_workgroups_indirect(&scratch.dispatch, at);
        }
        drop(pass);
        Ok(output)
    }

    /// The sizing and walk bind groups of `pass`.
    fn pass_groups(
        &self,
        device: &wgpu::Device,
        bound: Bound<'_>,
        pass: DagWalkPass,
    ) -> (wgpu::BindGroup, wgpu::BindGroup) {
        let Bound {
            input,
            output,
            scratch,
        } = bound;
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("dag walk pass"),
            contents: bytemuck::bytes_of(&pass),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let args = bind(
            device,
            &self.args_layout,
            &[
                (PARAMS_BINDING, &uniform),
                (COUNTS_BINDING, &output.counts),
                (DISPATCH_BINDING, &scratch.dispatch),
            ],
        );
        let walk = bind(
            device,
            &self.walk_layout,
            &[
                (PARAMS_BINDING, &uniform),
                (OBJECTS_BINDING, input.objects),
                (LODS_BINDING, input.lods),
                (NODES_BINDING, input.nodes),
                (TREE_BINDING, input.tree),
                (QUEUE_BINDING, &scratch.queue),
                (COUNTS_BINDING, &output.counts),
                (OUT_BINDING, &output.drawn),
            ],
        );
        (args, walk)
    }
}

/// The zeroed output of `params` and the counts of a walk of `widths`
/// passes, every instance at the root.
fn walk_output(device: &wgpu::Device, params: &ClusterLodParams, widths: &[u32]) -> DagWalkOutput {
    let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
    let drawn = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dag walk output"),
        size: cluster_lod_output_bytes(params),
        usage,
        mapped_at_creation: false,
    });
    let mut counts = vec![0_u32; widths.len() + 1];
    counts[0] = params.instances;
    let counts = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("dag walk counts"),
        contents: bytemuck::cast_slice(&counts),
        usage,
    });
    DagWalkOutput { drawn, counts }
}

/// The pass record of pass `depth` of a walk of `params` along `plan`.
fn walk_pass(params: &ClusterLodParams, plan: DagWalkPlan, depth: u32) -> DagWalkPass {
    DagWalkPass {
        eye: params.eye,
        lod_scale: params.lod_scale,
        first_cluster: params.first_cluster,
        clusters: params.clusters,
        row: plan.row,
        room: plan.room,
        depth,
        padding: [0; 2],
    }
}

/// The queue of `plan`, its first region seeded with `instances` entries
/// at the root, and a dispatch record per pass of `widths`.
fn scratch(device: &wgpu::Device, instances: u32, plan: DagWalkPlan, widths: &[u32]) -> Scratch {
    let words = dag_walk_queue_bytes(u64::from(plan.room)) / std::mem::size_of::<u32>() as u64;
    let mut seeded = vec![0_u32; words as usize];
    seeded
        .chunks_exact_mut(2)
        .zip(0..instances)
        .for_each(|(entry, instance)| entry[0] = instance);
    let queue = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("dag walk queue"),
        contents: bytemuck::cast_slice(&seeded),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let dispatch = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dag walk dispatch"),
        size: DISPATCH_BYTES * widths.len() as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT,
        mapped_at_creation: false,
    });
    Scratch { queue, dispatch }
}
