//! Deterministic pseudo-random source shared by the calibration tests.
//!
//! One xorshift64 generator with uniform, normal and relative-noise helpers,
//! so the model, window and block tests do not each carry their own copy.

/// xorshift64 generator over a 64-bit state.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    /// Uniform value in `0.0..1.0`.
    pub(super) fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    }

    /// Standard normal value (Box-Muller transform).
    pub(super) fn normal(&mut self) -> f64 {
        let a = self.uniform();
        let b = self.uniform();
        (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }

    /// Uniform relative noise in `-fraction..=fraction`.
    pub(super) fn noise(&mut self, fraction: f64) -> f64 {
        1.0 + (self.uniform() * 2.0 - 1.0) * fraction
    }
}
