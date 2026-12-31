//! Calibration kernel for AVBD pair discovery.

use std::sync::Arc;

use glam::{Quat, Vec3};
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_wgpu_backend::calibration::{CalibrationBenchmark, CalibrationKernel, CalibrationWork};

use crate::AvbdEngine;

/// Increment when changes to CPU or GPU pair discovery affect their speed.
/// This version is incremented manually, not derived automatically.
pub const PAIR_DISCOVERY_CALIBRATION_VERSION: u32 = 6;

/// Subsystem name of the pair-discovery calibration in the cache.
pub const PAIR_DISCOVERY_SUBSYSTEM: &str = "physics.pair_discovery";

pub(super) const SPHERES: &str = "spheres";
pub(super) const MIXED: &str = "mixed";
pub(super) const SPARSE: &str = "sparse";
pub(super) const SPARSE_MIXED: &str = "sparse_mixed";

/// Five body counts per class: the former 1000/4096/10648 sizes plus 256 and
/// 2048 so both paths have enough points for a linear time model T(N) = a + bN.
const SIZES: &[usize] = &[256, 1_000, 2_048, 4_096, 10_648];
const PAIRS_PER_BODY_CAPACITY: usize = 10;
/// Exponent of the cubic lattice: `side^3` bodies.
const LATTICE_DIMENSIONS: u32 = 3;

/// Smallest cubic grid side that holds `size` bodies, preserving the density
/// of the dense classes for any size.
fn side_for(size: usize) -> usize {
    let mut side = 1usize;
    while (side as u128).pow(LATTICE_DIMENSIONS) < size as u128 {
        side += 1;
    }
    side
}

#[cfg(test)]
static PREPARE_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
pub(super) fn prepare_count() -> usize {
    PREPARE_COUNT.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(test)]
pub(super) fn reset_prepare_count() {
    PREPARE_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
}

pub(super) struct PairBenchmark {
    pub(super) solver: Arc<GpuPairDiscovery>,
    reusable: std::sync::Mutex<Vec<(usize, Arc<GpuPairDiscovery>)>>,
}

impl PairBenchmark {
    pub(super) fn new(solver: Arc<GpuPairDiscovery>) -> Self {
        Self {
            solver,
            reusable: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn solver_for(&self, size: usize) -> Result<Arc<GpuPairDiscovery>, String> {
        let mut cached = self.reusable.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, solver)) = cached.iter().find(|(n, _)| *n == size) {
            return Ok(solver.clone());
        }
        // Keep only the current size to bound GPU memory.
        cached.clear();
        let (device, queue) = self.solver.device_and_queue();
        let solver = Arc::new(
            GpuPairDiscovery::new(device, queue, size + 1, size * PAIRS_PER_BODY_CAPACITY)
                .map_err(|e| e.to_string())?,
        );
        cached.push((size, solver.clone()));
        Ok(solver)
    }
}

struct PairKernel {
    cpu: AvbdEngine,
    gpu: AvbdEngine,
    solver: Arc<GpuPairDiscovery>,
}

impl CalibrationBenchmark for PairBenchmark {
    fn subsystem(&self) -> &'static str {
        PAIR_DISCOVERY_SUBSYSTEM
    }

    fn version(&self) -> u32 {
        PAIR_DISCOVERY_CALIBRATION_VERSION
    }

    fn classes(&self) -> &'static [&'static str] {
        &[SPHERES, MIXED, SPARSE, SPARSE_MIXED]
    }

    fn sizes(&self) -> &'static [usize] {
        SIZES
    }

    fn prepare(&self, class: &str, size: usize) -> Result<Box<dyn CalibrationKernel>, String> {
        #[cfg(test)]
        PREPARE_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if size == 0 {
            return Err("calibration size must be positive".to_owned());
        }
        let cpu = build_scene(class, size, side_for(size));
        let gpu = cpu.clone();
        let solver = self.solver_for(size)?;
        Ok(Box::new(PairKernel { cpu, gpu, solver }))
    }

    fn finish(&self) {
        self.reusable
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    fn run_with_threads(
        &self,
        threads: usize,
        job: &mut (dyn FnMut() -> Result<(), String> + Send),
    ) -> Result<(), String> {
        // Physics normally calls the global pool from an external thread.
        // Running inside a dedicated worker changes scheduling overhead, so
        // measure in the same context whenever the thread counts match.
        if threads == rayon::current_num_threads() {
            return job();
        }
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map_err(|e| e.to_string())?;
        pool.install(job)
    }
}

const SPACING: f32 = 0.95;
const RADIUS: f32 = 0.5;
const MIXED_ROTATION_Y: f32 = 0.37;
const MIXED_ROTATION_Z: f32 = 0.13;
const MIXED_ROTATION_X: f32 = 0.23;
const MIXED_ROTATION_OFFSET: f32 = 0.11;

fn build_scene(class: &str, size: usize, side: usize) -> AvbdEngine {
    let mut engine = AvbdEngine::new(Vec3::ZERO);
    let sparse = matches!(class, SPARSE | SPARSE_MIXED);
    let mixed = matches!(class, MIXED | SPARSE_MIXED);
    (0..size).for_each(|i| {
        let [x, y, z] = [i % side, (i / side) % side, i / (side * side)];
        let dense = Vec3::new(
            x as f32 * SPACING,
            y as f32 * SPACING + RADIUS,
            z as f32 * SPACING,
        );
        let chain = Vec3::new(i as f32 * SPACING, RADIUS, 0.0);
        let position = [dense, chain][usize::from(sparse)];
        let rotation =
            Quat::from_rotation_y(MIXED_ROTATION_Y * x as f32 + MIXED_ROTATION_Z * z as f32)
                * Quat::from_rotation_x(MIXED_ROTATION_X * y as f32 + MIXED_ROTATION_OFFSET);
        let body = if mixed && (x + y + z) % 2 == 1 {
            let mut body = RigidBody::new_box(position, Vec3::splat(RADIUS), 1.0);
            body.orientation = rotation;
            body
        } else {
            RigidBody::new_sphere(position, RADIUS, 1.0)
        };
        engine.add_body(body);
    });
    engine.ensure_scratch();
    engine
}

impl CalibrationKernel for PairKernel {
    fn run_cpu(&mut self) -> Result<CalibrationWork, String> {
        let (_, pairs) = self.cpu.generate_pairs_counted();
        Ok(CalibrationWork {
            units: pairs as u64,
            items: self.cpu.bodies.len() as u64,
        })
    }

    fn run_gpu(&mut self) -> Result<CalibrationWork, String> {
        // Include the same support check as an actual device pass.
        self.gpu
            .gpu_pair_scene_supported()
            .map_err(|e| format!("{e:?}"))?;
        let input = self
            .gpu
            .gpu_pair_stage_input()
            .map_err(|e| format!("{e:?}"))?;
        let output = self.solver.discover(&input).map_err(|e| e.to_string())?;
        let pairs = output.pairs.len() as u64;
        self.gpu.merge_gpu_discoveries(output.pairs);
        Ok(CalibrationWork {
            units: pairs,
            items: self.gpu.bodies.len() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibration_sizes_cover_each_class_with_at_least_five_sizes() {
        assert!(SIZES.len() >= 5);
        for old in [1_000, 4_096, 10_648] {
            assert!(SIZES.contains(&old), "legacy size {old} kept");
        }
    }

    #[test]
    fn scene_generator_supports_arbitrary_sizes_and_preserves_density() {
        assert_eq!(side_for(1_000), 10);
        assert_eq!(side_for(4_096), 16);
        assert_eq!(side_for(10_648), 22);
        assert_eq!(side_for(256), 7);
        assert_eq!(side_for(512), 8);
        assert_eq!(side_for(2_048), 13);
        for size in [256usize, 512, 1_000, 2_000, 4_096, 7_000, 10_648] {
            let side = side_for(size);
            assert!(side * side * side >= size);
            assert!(side == 1 || (side - 1) * (side - 1) * (side - 1) < size);
            for class in [SPHERES, MIXED, SPARSE, SPARSE_MIXED] {
                let engine = build_scene(class, size, side);
                assert_eq!(engine.bodies.len(), size, "{class} {size}");
            }
        }
        // Dense classes use the same spacing at every size, so density per
        // body stays constant; sparse chain keeps one row.
        let dense = build_scene(SPHERES, 2_000, side_for(2_000));
        let spacing = dense.bodies[1].position - dense.bodies[0].position;
        assert!((spacing.x - SPACING).abs() < 1e-6);
        let sparse = build_scene(SPARSE, 2_000, side_for(2_000));
        assert!((sparse.bodies[1].position.x - sparse.bodies[0].position.x - SPACING).abs() < 1e-6);
        assert!(
            sparse
                .bodies
                .iter()
                .all(|b| (b.position.y - RADIUS).abs() < 1e-6)
        );
    }
}
