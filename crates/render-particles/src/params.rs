//! Packed parameter uniform of the particle kernels.
//!
//! Every column is a `vec4<f32>` (the WGSL uniform layout), so the struct is a
//! plain `[[f32; 4]; PARAM_COLUMNS]`: no padding rules of its own, and the
//! shader's `ParticleParams` declares exactly one `vec4` field per column. The
//! column/lane constants live in [`ornis_gpu_abi::particles`] and are shared
//! with the shader.

use glam::Mat4;
use glam::Vec3;
use ornis_gpu_abi::particles::PARAM_COLUMNS;
use ornis_gpu_abi::particles::VEC4_LANES;

/// The particle parameter uniform, column by column.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleParams {
    columns: [[f32; VEC4_LANES]; PARAM_COLUMNS],
}

impl Default for ParticleParams {
    fn default() -> Self {
        Self {
            columns: [[0.0; VEC4_LANES]; PARAM_COLUMNS],
        }
    }
}

impl ParticleParams {
    /// WGSL name of the host struct.
    pub const WGSL_NAME: &'static str = "ParticleParams";
    /// Size in bytes: one `vec4` per column.
    pub const BYTE_SIZE: usize = PARAM_COLUMNS * 16;

    /// An all-zero block.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes one whole column.
    pub fn set_column(&mut self, column: usize, values: [f32; VEC4_LANES]) {
        if let Some(slot) = self.columns.get_mut(column) {
            *slot = values;
        }
    }

    /// Reads one whole column.
    #[must_use]
    pub fn column(&self, column: usize) -> [f32; VEC4_LANES] {
        self.columns
            .get(column)
            .copied()
            .unwrap_or([0.0; VEC4_LANES])
    }

    /// Writes lane `lane` of `column`.
    pub fn set_lane(&mut self, column: usize, lane: usize, value: f32) {
        if let Some(inner) = self
            .columns
            .get_mut(column)
            .and_then(|slot| slot.get_mut(lane))
        {
            *inner = value;
        }
    }

    /// Reads lane `lane` of `column`.
    #[must_use]
    pub fn lane(&self, column: usize, lane: usize) -> f32 {
        self.column(column).get(lane).copied().unwrap_or(0.0)
    }

    /// Writes a `vec3` into lanes `first..first + 3` of `column`.
    pub fn set_vec3(&mut self, column: usize, first: usize, value: Vec3) {
        self.set_lane(column, first, value.x);
        self.set_lane(column, first + 1, value.y);
        self.set_lane(column, first + 2, value.z);
    }

    /// Writes a `mat4` as four consecutive columns (column-major, matching
    /// the WGSL `mat4x4<f32>` the shader multiplies).
    pub fn set_mat4(&mut self, column: usize, value: Mat4) {
        for index in 0..VEC4_LANES {
            self.set_column(column + index, value.col(index).to_array());
        }
    }
}

/// Number of distinct lattice indices of the 32-bit lattice hash.
const LATTICE_PERIOD: f64 = 4_294_967_296.0;

/// Evolution shift `evolution · time` of the turbulence potential, split
/// into whole lattice cells and the remaining fraction.
///
/// The curl noise is not periodic in time, so wrapping the simulation time
/// itself would make the field jump. Instead the whole cells advance the
/// integer lattice index and only the fraction is added as a float: the
/// field continues across every cell boundary, and the fraction keeps `f32`
/// precision however long the simulation runs. The cells wrap modulo `2^32`,
/// which is how the lattice hash already indexes its cells, so that wrap is
/// continuous too.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct EvolutionShift {
    /// Fractional part in `0..1`.
    pub fraction: f32,
    /// Whole lattice cells modulo `2^32`.
    pub cell: u32,
}

impl EvolutionShift {
    /// Splits the shift of `field` at simulation `time` in seconds. Fields
    /// other than turbulence have no shift.
    pub(crate) fn new(evolution: f32, time: f64) -> Self {
        let shift = f64::from(evolution) * time;
        if !shift.is_finite() {
            return Self::default();
        }
        let whole = shift.floor();
        let fraction = (shift - whole) as f32;
        let cell = whole.rem_euclid(LATTICE_PERIOD) as u32;
        if fraction >= 1.0 {
            // Rounding to `f32` carried the fraction into the next cell.
            Self {
                fraction: 0.0,
                cell: cell.wrapping_add(1),
            }
        } else {
            Self { fraction, cell }
        }
    }

    /// Evolution shift of `field` at simulation `time`.
    pub(crate) fn for_field(field: super::ParticleField, time: f64) -> Self {
        let evolution = match field.sanitized() {
            super::ParticleField::Turbulence { evolution, .. } => evolution,
            super::ParticleField::None | super::ParticleField::Attractor { .. } => 0.0,
        };
        Self::new(evolution, time)
    }
}
