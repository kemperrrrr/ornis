//! Calibration kernel for AVBD pair discovery.

use std::sync::Arc;

use glam::{Quat, Vec3};
use ornis_physics_core::body::RigidBody;
use ornis_physics_core::engine::PhysicsEngine;
use ornis_physics_gpu_avbd::GpuPairDiscovery;
use ornis_wgpu_backend::calibration::{
    Calibration, CalibrationBenchmark, CalibrationKernel, CalibrationWork,
};

use crate::AvbdEngine;

/// Increment when changes to CPU or GPU pair discovery affect their speed.
pub const PAIR_DISCOVERY_CALIBRATION_VERSION: u32 = 1;

pub(super) const SPHERES: &str = "spheres";
pub(super) const MIXED: &str = "mixed";
pub(super) const SPARSE: &str = "sparse";
pub(super) const SPARSE_MIXED: &str = "sparse_mixed";

const SIZES: &[usize] = &[1_000, 4_096, 10_648];
const SIDES: [(usize, usize); 3] = [(1_000, 10), (4_096, 16), (10_648, 22)];
const PAIRS_PER_BODY_CAPACITY: usize = 10;

pub(super) struct PairBenchmark {
    pub(super) solver: Arc<GpuPairDiscovery>,
}

struct PairKernel {
    cpu: AvbdEngine,
    gpu: AvbdEngine,
    solver: GpuPairDiscovery,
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
        let side = SIDES
            .iter()
            .find(|(n, _)| *n == size)
            .map(|(_, side)| *side)
            .ok_or_else(|| format!("unknown calibration size {size}"))?;
        let cpu = build_scene(class, size, side);
        let gpu = cpu.clone();
        let (device, queue) = self.solver.device_and_queue();
        let solver = GpuPairDiscovery::new(device, queue, size + 1, size * PAIRS_PER_BODY_CAPACITY)
            .map_err(|e| e.to_string())?;
        Ok(Box::new(PairKernel { cpu, gpu, solver }))
    }

    fn run_with_threads(
        &self,
        threads: usize,
        job: &mut (dyn FnMut() -> Result<(), String> + Send),
    ) -> Result<(), String> {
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

/// Select the measured workload class from shape type and pairs per body.
/// The density boundary is derived from the calibration measurements.
pub(super) fn workload_class(
    calibration: &Calibration,
    pairs: u64,
    bodies: u64,
    mixed: bool,
    on_gpu: bool,
) -> &'static str {
    let (dense, sparse) = if mixed {
        (MIXED, SPARSE_MIXED)
    } else {
        (SPHERES, SPARSE)
    };
    let density = pairs as f64 / bodies.max(1) as f64;
    let dense_density = calibration
        .classes
        .get(dense)
        .and_then(|c| c.median_density());
    let sparse_density = calibration
        .classes
        .get(sparse)
        .and_then(|c| c.median_density());
    let (Some(high), Some(low)) = (dense_density, sparse_density) else {
        return dense;
    };
    if low <= 0.0 || high <= low {
        return dense;
    }
    const SCALE: f64 = 10_000.0;
    let band = ornis_wgpu_backend::calibration::logarithmic_band(
        (low * SCALE).round() as u64,
        (high * SCALE).round() as u64,
    );
    let scaled = (density * SCALE).round() as u64;
    let is_dense = if on_gpu {
        scaled >= band.to_cpu
    } else {
        scaled >= band.to_gpu
    };
    if is_dense { dense } else { sparse }
}
