//! GPU-only brackets for the static joint mannequin g-buffer probe.
//!
//! The start and end are empty timestamped compute passes, surrounding
//! both parts' compact, DAG walk/cull (when enabled), and g-buffer draws.
//! CPU staging, uploads, lighting/composite and query readback are outside.

use glam::Mat4;

use super::mannequin_joint_gpu::{JointMode, draw_joint, stage_joint};
use super::{GbufferTargets, Renderer3D};
use crate::mesh::Mesh;

const WARMUP: u32 = 5;
const SAMPLES: u32 = 20;
const WORD_BYTES: u64 = std::mem::size_of::<u64>() as u64;
const SLOTS: u32 = 4;

/// Timestamp bracket resources. No wall-clock fallback: unavailable means no GPU measurement.
pub(super) struct Timer {
    pipeline: wgpu::ComputePipeline,
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    period: f64,
}

impl Timer {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mannequin timestamp bracket"),
            source: wgpu::ShaderSource::Wgsl("@compute @workgroup_size(1) fn main() {}".into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("mannequin timestamp bracket"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let count = (WARMUP + SAMPLES) * SLOTS;
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("mannequin timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mannequin timestamp resolve"),
            size: u64::from(count) * WORD_BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Some(Self {
            pipeline,
            queries,
            resolve,
            period: f64::from(queue.get_timestamp_period()),
        })
    }

    fn bracket(&self, encoder: &mut wgpu::CommandEncoder, first: u32) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("mannequin bracket"),
            timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                query_set: &self.queries,
                beginning_of_pass_write_index: Some(first),
                end_of_pass_write_index: Some(first + 1),
            }),
        });
        pass.set_pipeline(&self.pipeline);
        pass.dispatch_workgroups(1, 1, 1);
    }

    /// Median and p90 microseconds. The first five samples are warmup;
    /// all timestamps are read once, only after all measured submits.
    pub(super) fn measure(
        &self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        renderers: &[Renderer3D; 2],
        meshes: &[Mesh; 2],
        vp: Mat4,
        mode: JointMode,
    ) -> Option<(f64, f64)> {
        let g = GbufferTargets {
            albedo: &renderers[0].gbuffer.albedo_view,
            normal: &renderers[0].gbuffer.normal_view,
            material_id: &renderers[0].gbuffer.material_id_view,
            world_position: &renderers[0].gbuffer.world_position_view,
            material_params: &renderers[0].gbuffer.material_params_view,
            depth: &renderers[0].gbuffer.depth_view,
            motion: None,
            previous_depth: None,
        };
        for sample in 0..WARMUP + SAMPLES {
            stage_joint((device, queue), renderers, meshes, vp, mode);
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("mannequin timed gbuffer"),
            });
            let first = sample * SLOTS;
            self.bracket(&mut encoder, first);
            draw_joint(device, &mut encoder, &g, renderers, meshes, mode);
            self.bracket(&mut encoder, first + 2);
            queue.submit([encoder.finish()]);
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.resolve_query_set(
            &self.queries,
            0..(WARMUP + SAMPLES) * SLOTS,
            &self.resolve,
            0,
        );
        queue.submit([encoder.finish()]);
        let bytes = crate::read_bytes_back(device, queue, &self.resolve, self.resolve.size())?;
        let words: Vec<u64> = bytes
            .chunks_exact(WORD_BYTES as usize)
            .map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
            .collect();
        let mut samples = Vec::with_capacity(SAMPLES as usize);
        for sample in WARMUP..WARMUP + SAMPLES {
            let first = (sample * SLOTS) as usize;
            let start = words[first + 1];
            let end = words[first + 2];
            let ticks = end.checked_sub(start).filter(|&n| start > 0 && n > 0)?;
            samples.push(ticks as f64 * self.period / 1000.0);
        }
        samples.sort_by(f64::total_cmp);
        let middle = samples.len() / 2;
        Some((
            (samples[middle - 1] + samples[middle]) / 2.0,
            samples[(samples.len() * 9 / 10) - 1],
        ))
    }
}
