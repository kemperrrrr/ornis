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
pub const PAIR_DISCOVERY_CALIBRATION_VERSION: u32 = 5;

pub(super) const SPHERES: &str = "spheres";
pub(super) const MIXED: &str = "mixed";
pub(super) const SPARSE: &str = "sparse";
pub(super) const SPARSE_MIXED: &str = "sparse_mixed";

const SIZES: &[usize] = &[1_000, 4_096, 10_648];
const SIDES: [(usize, usize); 3] = [(1_000, 10), (4_096, 16), (10_648, 22)];
const PAIRS_PER_BODY_CAPACITY: usize = 10;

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
        "physics.pair_discovery"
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
        let side = SIDES
            .iter()
            .find(|(n, _)| *n == size)
            .map(|(_, side)| *side)
            .ok_or_else(|| format!("unknown calibration size {size}"))?;
        let cpu = build_scene(class, size, side);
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
