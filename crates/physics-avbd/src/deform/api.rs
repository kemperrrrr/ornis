//! Public observation and standalone-stepping API of deformable bodies.

use glam::Vec3;

use super::element::Element;
use super::{DeformableBody, HALF, TET_VERTS, TRI_VERTS};
use ornis_physics_core::constants::TET_VOLUME_DIVISOR;

impl DeformableBody {
    /// Number of particles.
    // qual:test_helper
    pub fn particle_count(&self) -> usize {
        self.positions.len()
    }

    /// Position of particle `index`.
    pub fn position(&self, index: usize) -> Option<Vec3> {
        self.positions.get(index).copied()
    }

    /// Move particle `index` (pins keep their new position: the pin is the
    /// stored position, not a separate anchor). Returns `false` for an
    /// out-of-range index or a non-finite position.
    // qual:test_helper
    pub fn set_position(&mut self, index: usize, position: Vec3) -> bool {
        if !position.is_finite() {
            return false;
        }
        match self.positions.get_mut(index) {
            Some(slot) => {
                *slot = position;
                true
            }
            None => false,
        }
    }

    /// Pin particle `index` exactly (zero inverse mass). Returns `false` for
    /// an out-of-range index.
    pub fn pin(&mut self, index: usize) -> bool {
        match self.inv_masses.get_mut(index) {
            Some(slot) => {
                *slot = 0.0;
                true
            }
            None => false,
        }
    }

    /// Whether particle `index` is pinned (zero inverse mass); `false` for an
    /// out-of-range index.
    pub fn is_pinned(&self, index: usize) -> bool {
        self.inv_masses.get(index).is_some_and(|&inv| inv <= 0.0)
    }

    /// Set the inverse mass of particle `index` (`0` pins it; a finite
    /// non-negative value releases it). Returns `false` for an out-of-range
    /// index or an invalid value.
    // qual:test_helper
    pub fn set_inverse_mass(&mut self, index: usize, inverse_mass: f32) -> bool {
        if !inverse_mass.is_finite() || inverse_mass < 0.0 {
            return false;
        }
        match self.inv_masses.get_mut(index) {
            Some(slot) => {
                *slot = inverse_mass;
                true
            }
            None => false,
        }
    }

    /// Set the velocity of particle `index` (m/s, seeds the next inertial
    /// prediction). Returns `false` for an out-of-range index or a non-finite
    /// value.
    // qual:test_helper
    pub fn set_velocity(&mut self, index: usize, velocity: Vec3) -> bool {
        if !velocity.is_finite() {
            return false;
        }
        match self.velocities.get_mut(index) {
            Some(slot) => {
                *slot = velocity;
                true
            }
            None => false,
        }
    }

    /// Particle positions in index order (snapshot).
    pub fn positions(&self) -> Vec<Vec3> {
        self.positions.clone()
    }

    /// Particle velocities in index order (snapshot).
    // qual:test_helper
    pub fn velocities(&self) -> Vec<Vec3> {
        self.velocities.clone()
    }

    /// Cloth surface triangles (CCW from outside), indices into the particle
    /// array.
    pub fn surface(&self) -> &[[u32; TRI_VERTS]] {
        &self.surface
    }

    /// Elastic potential energy of the current configuration.
    // qual:test_helper
    pub fn elastic_energy(&self) -> f32 {
        self.elements
            .iter()
            .map(|e| e.energy(&self.positions))
            .sum()
    }

    /// Kinetic energy of the current velocities.
    // qual:test_helper
    pub fn kinetic_energy(&self) -> f32 {
        self.velocities
            .iter()
            .zip(&self.inv_masses)
            .filter(|(_, inv)| **inv > 0.0)
            .map(|(v, inv)| HALF * v.length_squared() / inv)
            .sum()
    }

    /// Signed volume of the tet filling (m^3, positive at rest). Cloth
    /// bodies carry no tets and report `0`.
    pub fn volume(&self) -> f32 {
        let mut volume = 0.0f32;
        for element in &self.elements {
            let Element::Tet(tet) = element else {
                continue;
            };
            let p: [Vec3; TET_VERTS] = tet.v.map(|i| self.positions[i as usize]);
            volume += (p[1] - p[0]).dot((p[2] - p[0]).cross(p[3] - p[0])) / TET_VOLUME_DIVISOR;
        }
        volume
    }

    /// Advance this body standalone (no rigid coupling): one inertial
    /// prediction, `iterations` VBD sweeps, then the BDF1 velocity update.
    ///
    /// This is the same begin/sweep/end sequence the AVBD engine runs per
    /// step; exposed for tests, tools and convergence studies.
    // qual:test_helper
    pub fn step_standalone(&mut self, h: f32, gravity: Vec3, iterations: usize) {
        if !h.is_finite() || h <= 0.0 {
            return;
        }
        self.begin_step(h, gravity);
        for _ in 0..iterations {
            self.solve_sweep(h);
        }
        self.end_step(h);
    }
}
