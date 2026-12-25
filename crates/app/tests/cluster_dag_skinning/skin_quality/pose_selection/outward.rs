//! A narrowly scoped outward-rounded witness-distance experiment.
//!
//! Under IEEE-754 round-to-nearest, gradual underflow, correctly rounded
//! operations and no reassociation, one successor after each nonnegative
//! operation bounds its exact result. This bounds distances between the
//! *already rounded f32 CPU vertices*, not ideal skinning or GPU vertices.
use std::collections::HashMap;

use super::Triangle;
use glam::Vec3;

fn up(value: f64) -> Option<f64> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    if value == 0.0 {
        return Some(0.0);
    }
    let result = f64::from_bits(value.to_bits() + 1);
    result.is_finite().then_some(result)
}

pub(super) fn distance(a: Vec3, b: Vec3) -> Option<f64> {
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    let mut sum = 0.0;
    for (a, b) in a.to_array().into_iter().zip(b.to_array()) {
        let difference = up((f64::from(a) - f64::from(b)).abs())?;
        let square = up(difference * difference)?;
        sum = up(sum + square)?;
    }
    up(sum.sqrt())
}

pub(super) fn triangle(source: Triangle, target: Triangle) -> Option<f64> {
    let mut result = 0.0_f64;
    for p in source {
        let mut best = f64::INFINITY;
        for q in target {
            best = best.min(distance(p, q)?);
        }
        result = result.max(best);
    }
    Some(result)
}

#[test]
fn outward_covers_known_round_down_and_extremes() {
    let bound = distance(Vec3::ONE, Vec3::ZERO).unwrap();
    let sig = u128::from((1_u64 << 52) | (bound.to_bits() & ((1_u64 << 52) - 1)));
    assert!(sig * sig >= 3_u128 << 104);
    assert_eq!(distance(Vec3::ZERO, Vec3::ZERO), Some(0.0));
    assert!(
        distance(Vec3::splat(f32::MAX), Vec3::splat(-f32::MAX))
            .unwrap()
            .is_finite()
    );
    assert!(distance(Vec3::splat(f32::from_bits(1)), Vec3::ZERO).unwrap() > 0.0);
    assert!(distance(Vec3::splat(f32::NAN), Vec3::ZERO).is_none());
}

#[test]
fn triangle_witness_upward_and_rejects_invalid() {
    let bound = triangle([Vec3::ONE; 3], [Vec3::ZERO; 3]).unwrap();
    assert!(bound > super::triangle_witness_bound([Vec3::ONE; 3], [Vec3::ZERO; 3]));
    assert!(triangle([Vec3::splat(f32::NAN); 3], [Vec3::ZERO; 3]).is_none());
}

/// Full directed walk: BVH only chooses an actual target triangle. Its
/// optimality and search rounding do not enter the witness construction.
/// A failed query refuses the bound. Surface validity is a precondition.
pub(super) fn directed(source: &super::Surface, target: &super::Surface) -> Option<f64> {
    let mut result = 0.0_f64;
    for &face in source.triangles() {
        let center =
            ((face[0].as_dvec3() + face[1].as_dvec3() + face[2].as_dvec3()) / 3.0).as_vec3();
        let witness = target.nearest_triangle(center)?;
        result = result.max(triangle(face, witness)?);
    }
    Some(result)
}

// Exact face keys ignore vertex order but not position bits. A match returns
// an actual target face; no geometric equivalence is inferred from proximity.
fn face_key(face: Triangle) -> [[u32; 3]; 3] {
    let mut key = face.map(|p| p.to_array().map(f32::to_bits));
    key.sort_unstable();
    key
}

/// Exact-face hash lookup, then a deterministic arbitrary target witness.
/// No spatial query. A miss remains conservative but can be very loose.
pub(super) fn cheap(source: &super::Surface, target: &super::Surface) -> Option<f64> {
    let from = source.triangles();
    let to = target.triangles();
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let lookup: HashMap<_, _> = to.iter().copied().map(|t| (face_key(t), t)).collect();
    let mut result = 0.0_f64;
    for (i, &face) in from.iter().enumerate() {
        let witness = lookup
            .get(&face_key(face))
            .copied()
            .unwrap_or(to[i * to.len() / from.len()]);
        result = result.max(triangle(face, witness)?);
    }
    Some(result)
}

#[test]
fn full_and_cheap_walk_bound_translated_faces_and_reject_boundary() {
    use super::{Assurance, Candidate, Choice, Surface, choose};
    let a = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let b = a.map(|v| v + Vec3::Z * 0.25);
    let indices = [[0, 1, 2]];
    let src = Surface::new(&indices, &a);
    let dst = Surface::new(&indices, &b);
    let full = directed(&src, &dst).unwrap();
    let fast = cheap(&src, &dst).unwrap();
    assert!(full >= 0.25 && fast >= 0.25);
    let c = Candidate {
        triangles: 1,
        bound: full,
        uniform_level: true,
    };
    assert_eq!(
        choose(&[c], full, true, Assurance::Certified),
        Choice::Source
    );
    assert_eq!(
        choose(&[c], 0.249, true, Assurance::Experimental),
        Choice::Source
    );
    let mixed = Candidate {
        uniform_level: false,
        ..c
    };
    assert_eq!(
        choose(&[mixed], 1.0, true, Assurance::Experimental),
        Choice::Source
    );
}

#[test]
fn cheap_finds_same_faces_even_when_order_changes() {
    use super::Surface;
    let points = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    let a = Surface::new(&[[0, 1, 2], [0, 2, 3]], &points);
    let b = Surface::new(&[[3, 2, 0], [2, 1, 0]], &points);
    assert_eq!(cheap(&a, &b), Some(0.0));
    assert_eq!(cheap(&b, &a), Some(0.0));
}

#[test]
fn cheap_witness_can_be_safe_but_too_loose() {
    use super::Surface;
    let a = [Vec3::ZERO, Vec3::X, Vec3::Y];
    let b = a.map(|p| p + 10.0 * Vec3::X);
    let mut points = a.to_vec();
    points.extend(b);
    points.extend(a.map(|p| p + 0.1 * Vec3::Z));
    let source = Surface::new(&[[0, 1, 2], [3, 4, 5]], &points);
    let target = Surface::new(&[[3, 4, 5], [6, 7, 8]], &points);
    let full = directed(&source, &target).unwrap();
    let proxy = cheap(&source, &target).unwrap();
    assert!(full < 0.2 && proxy > 1.0);
}
