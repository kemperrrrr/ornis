//! Distance-chain construction: a one-column chain of particles joined by
//! edge elements.
//!
//! The chain is the simplest elastic body that exercises the element path
//! (chain stretch, pins, element CSR) and the M1 GPU parity gate.

use glam::Vec3;

use super::DeformableBody;
use super::builder::{CLOTH_CONTACT_RADIUS_FRAC, DEFAULT_SOFT_FRICTION};
use super::edge::Edge;
use super::element::Element;
use crate::soft::ClothPin;

/// Distance-chain construction parameters for
/// [`DeformableBody::strand`](DeformableBody::strand).
///
/// A strand is a one-column chain of particles joined by distance (edge)
/// elements: the simplest elastic body that exercises the element path
/// (chain stretch, pins, warm-started element rows).
#[derive(Clone, Copy, Debug)]
pub struct StrandDesc {
    /// Top particle position (the chain runs toward `-Y`).
    pub origin: Vec3,
    /// Number of particles.
    pub count: usize,
    /// Particle spacing and edge rest length (m).
    pub spacing: f32,
    /// Mass per particle (kg).
    pub mass: f32,
    /// Edge penalty stiffness (N/m).
    pub stiffness: f32,
    /// Which particles start pinned (`TopRow` pins the first particle of a
    /// one-column chain).
    pub pin: ClothPin,
}

impl StrandDesc {
    /// Chain of `count` particles with unit defaults: 0.1 m spacing, 1 kg per
    /// particle, stiffness `1e3`, no pins.
    pub fn new(origin: Vec3, count: usize) -> Self {
        Self {
            origin,
            count,
            spacing: 0.1,
            mass: 1.0,
            stiffness: 1.0e3,
            pin: ClothPin::None,
        }
    }
}

impl DeformableBody {
    /// Distance chain: `desc.count` particles stacked toward `-Y` at
    /// `desc.spacing`, one edge element per consecutive pair, and pins from
    /// `desc.pin` applied to the one-column grid (`TopRow` pins the first
    /// particle).
    ///
    /// The rest length of every edge is the spacing at construction, so the
    /// chain starts stress-free. Degenerate counts (fewer than two particles)
    /// still produce particles but no elements.
    // qual:test_helper
    pub fn strand(desc: StrandDesc) -> Self {
        let mut body = Self::empty();
        body.add_strand_particles(&desc);
        body.add_strand_edges(&desc);
        body.apply_cloth_pins(desc.pin, 1, desc.count);
        body.rebuild_element_csr();
        body.with_soft_defaults(desc.spacing)
    }

    /// Particles of a distance chain, stacked toward `-Y`.
    fn add_strand_particles(&mut self, desc: &StrandDesc) {
        for row in 0..desc.count {
            self.push_particle(
                desc.origin - Vec3::Y * (row as f32 * desc.spacing),
                desc.mass,
            );
        }
    }

    /// One distance element per consecutive particle pair, at rest length.
    fn add_strand_edges(&mut self, desc: &StrandDesc) {
        for row in 0..desc.count.saturating_sub(1) {
            self.push_element(Element::Edge(Edge {
                v: [row as u32, row as u32 + 1],
                rest_length: desc.spacing,
                stiffness: desc.stiffness,
            }));
        }
    }

    /// Contact defaults derived from the particle spacing.
    fn with_soft_defaults(mut self, spacing: f32) -> Self {
        self.contact_radius = spacing * CLOTH_CONTACT_RADIUS_FRAC;
        self.friction = DEFAULT_SOFT_FRICTION;
        self
    }
}
