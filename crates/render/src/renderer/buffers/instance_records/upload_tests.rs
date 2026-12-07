//! #337 review F-03: the dirty-run upload. [`upload_ranges`] picks the
//! write runs, and on a device the per-object buffer read back after
//! every upload equals the record cache, frame after frame — static,
//! sparse, scattered, regrown and rebuilt frames alike.

use super::super::super::{Renderer3D, read_lock, test_util};
use super::super::{InstanceData, MaterialIdx};
use super::{DirtyRange, InstanceFrame, upload_ranges};
use glam::{Mat4, Vec3};
use ornis_core::{ComponentChanges, Entity};

fn run(start: u32, count: u32) -> DirtyRange {
    DirtyRange { start, count }
}

/// A static frame writes nothing; the reference switch still writes it.
#[test]
fn no_dirty_index_writes_nothing_unless_forced() {
    assert_eq!(upload_ranges(1000, Some(&[]), false), Vec::new());
    assert_eq!(upload_ranges(1000, Some(&[]), true), vec![run(0, 1000)]);
    assert_eq!(upload_ranges(0, None, true), Vec::new());
}

/// A rebuild (every index dirty) and a write without dirty indices are
/// one write over the frame.
#[test]
fn every_index_dirty_is_one_full_write() {
    let all: Vec<u32> = (0..64).collect();
    assert_eq!(upload_ranges(64, Some(&all), false), vec![run(0, 64)]);
    assert_eq!(upload_ranges(64, None, false), vec![run(0, 64)]);
}

/// Sparse runs stay apart across a wide clean gap and merge across a
/// small one.
#[test]
fn sparse_runs_merge_only_across_small_gaps() {
    let ranges = upload_ranges(100_000, Some(&[10, 11, 12, 20, 50_000]), false);
    assert_eq!(ranges, vec![run(10, 11), run(50_000, 1)]);
}

/// A scattered mover set (1 % on a stride) merges into most of the
/// frame, so it becomes one full write instead of many calls.
#[test]
fn scattered_movers_fall_back_to_one_full_write() {
    let movers: Vec<u32> = (0..100_000).step_by(100).collect();
    assert_eq!(
        upload_ranges(100_000, Some(&movers), false),
        vec![run(0, 100_000)]
    );
}

/// Device, queue and renderer of the readback test.
struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer3D,
    instances: Vec<InstanceData>,
    entities: Vec<Entity>,
}

impl Rig {
    fn new(n: usize) -> Option<Self> {
        let (device, queue) = test_util::try_device()?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            width: 64,
            height: 64,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = Renderer3D::new(&device, &config, 1);
        let mut rig = Self {
            device,
            queue,
            renderer,
            instances: Vec::new(),
            entities: Vec::new(),
        };
        rig.resize(n);
        Some(rig)
    }

    /// `n` instances in slot order, entity `i` at slot `i`.
    fn resize(&mut self, n: usize) {
        self.instances = (0..n)
            .map(|index| InstanceData {
                model_matrix: Mat4::from_translation(Vec3::new(index as f32, 0.0, 0.0)),
                normal_matrix: Mat4::IDENTITY,
                material_index: MaterialIdx::from_raw(0),
            })
            .collect();
        self.entities = (0..n as u32).map(Entity::new).collect();
    }

    /// Moves the instances at `indices` and returns their change feed
    /// (`exhaustive` for the first frame of a list).
    fn move_instances(&mut self, indices: &[usize], exhaustive: bool) -> ComponentChanges {
        for &index in indices {
            self.instances[index].model_matrix *= Mat4::from_translation(Vec3::Y);
        }
        ComponentChanges {
            ids: indices.iter().map(|&index| self.entities[index]).collect(),
            exhaustive,
        }
    }

    /// [`Self::move_instances`], then the production upload of the frame.
    fn upload_moved(&mut self, indices: &[usize], exhaustive: bool) -> Vec<u32> {
        let changes = self.move_instances(indices, exhaustive);
        let frame = InstanceFrame::new(&self.instances, &[], &self.entities);
        self.renderer
            .upload_instances_with_changes(&self.device, &self.queue, frame, &changes)
    }

    /// Panics unless the resident records equal the cached ones.
    fn assert_resident(&self, label: &str) {
        let records = self.renderer.staged_record_prefix(self.instances.len());
        assert_eq!(records.len(), self.instances.len(), "{label}: cache size");
        let bytes = std::mem::size_of_val(records.as_slice()) as u64;
        let buffer = read_lock(&self.renderer.per_object_buffer);
        let resident = crate::read_bytes_back(&self.device, &self.queue, &buffer, bytes)
            .expect("per-object readback");
        drop(buffer);
        let expected: &[u8] = bytemuck::cast_slice(&records);
        assert!(
            resident[..expected.len()] == *expected,
            "{label}: the per-object buffer differs from the record cache"
        );
    }
}

/// Every upload kind leaves the buffer equal to the cache: the first
/// (exhaustive) frame, the settle frame, a static frame (no write), a
/// sparse move (runs), a scattered move (full fallback), growth (new
/// buffer, full write) and a shrunk list (rebuild).
#[test]
fn dirty_uploads_keep_the_buffer_equal_to_the_cache() {
    let Some(mut rig) = Rig::new(4096) else {
        return;
    };
    let dirty = rig.upload_moved(&[], true);
    assert_eq!(dirty.len(), 4096, "first frame rebuilds");
    rig.assert_resident("first frame");
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("settle frame");
    assert!(rig.upload_moved(&[], false).is_empty(), "static frame");
    rig.assert_resident("static frame");
    assert_eq!(rig.upload_moved(&[3, 4, 2000], false), vec![3, 4, 2000]);
    rig.assert_resident("sparse move");
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("sparse settle");
    let scattered: Vec<usize> = (7..4096).step_by(100).collect();
    let _ = rig.upload_moved(&scattered, false);
    rig.assert_resident("scattered move");
    rig.resize(9000);
    let _ = rig.upload_moved(&[], false);
    rig.assert_resident("grown buffer");
    rig.resize(1000);
    let _ = rig.upload_moved(&[5], false);
    rig.assert_resident("shrunk list");
}

/// The test-util hook pair the culling bench times (staging, then
/// `write_instance_records` with the staged dirty indices) keeps the
/// same invariant as the production upload.
#[test]
fn staging_hooks_write_the_staged_dirty_runs() {
    let Some(mut rig) = Rig::new(512) else {
        return;
    };
    for (moved, exhaustive) in [(vec![], true), (vec![], false), (vec![9, 300], false)] {
        let changes = rig.move_instances(&moved, exhaustive);
        let frame = InstanceFrame::new(&rig.instances, &[], &rig.entities);
        let staged = rig
            .renderer
            .stage_instance_records_changed(&rig.device, frame, &changes);
        rig.renderer
            .write_instance_records(&rig.queue, &staged.records, Some(&staged.dirty));
        rig.assert_resident("staging hooks");
    }
}
