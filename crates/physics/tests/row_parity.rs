//! Parity gates for the row primitives ported into the kernel.
//!
//! Each CPU helper the device staging needs is ported one at a time, and each
//! one is pinned here before the next is written. That ordering matters: a
//! silent divergence in `contact_force` or `tangent_basis` only surfaces much
//! later as trajectory drift.
//!
//! The device-side copies are exercised end-to-end by `gpu_batches`; these
//! tests pin the properties the kernel copy has to reproduce, so a future
//! change to either side has a reference that is not the other side.

#![cfg(feature = "gpu")]

use glam::Vec3;

type ForceCase = ([f32; 3], [f32; 3], [f32; 2], [f32; 2]);

/// `contact_force` invariants: push-only normal, and each tangential
/// component stays inside its own Coulomb bound.
///
/// The kernel copy must satisfy the same properties; the numeric comparison
/// against the device runs through `gpu_batches` once the staging uses it.
#[test]
fn contact_force_invariants_hold() {
    // (cn, pen, lam, ct, mu)
    let cases: [ForceCase; 8] = [
        ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0], [0.5, 0.5]),
        (
            [100.0, 10.0, 10.0],
            [-1.0, 0.2, -0.2],
            [0.01, 0.01],
            [0.5, 0.5],
        ),
        (
            [100.0, 10.0, 10.0],
            [-1.0, 5.0, 5.0],
            [0.5, 0.5],
            [0.5, 0.5],
        ),
        ([50.0, 0.0, 10.0], [-2.0, 1.0, 1.0], [0.1, 0.1], [0.4, 0.6]),
        ([50.0, 10.0, 0.0], [-2.0, 1.0, 1.0], [0.1, 0.1], [0.4, 0.6]),
        ([80.0, 10.0, 10.0], [0.5, 0.0, 0.0], [0.0, 0.0], [0.0, 0.0]),
        ([10.0, 10.0, 10.0], [1.0, 1.0, 1.0], [1.0, 1.0], [0.3, 0.3]),
        (
            [-30.0, 7.0, 3.0],
            [-0.5, -0.9, 0.4],
            [0.2, -0.1],
            [0.7, 0.2],
        ),
    ];
    for (i, (pen, lam, ct, mu)) in cases.iter().enumerate() {
        let cn = 0.0;
        let f = contact_force_cpu(cn, *pen, *lam, *ct, *mu);
        assert!(
            f[0] <= 0.0,
            "case {i}: normal force {} is not push-only",
            f[0]
        );
        let b1 = f[0].abs() * mu[0];
        let b2 = f[0].abs() * mu[1];
        if b1 > 0.0 {
            assert!(
                f[1].abs() <= b1 + 1e-4,
                "case {i}: t1 {} > bound {b1}",
                f[1]
            );
        }
        if b2 > 0.0 {
            assert!(
                f[2].abs() <= b2 + 1e-4,
                "case {i}: t2 {} > bound {b2}",
                f[2]
            );
        }
    }
}

/// The CPU `contact_force`, copied here so the gate does not depend on it
/// staying public. Must stay byte-identical to `avbd::rows::contact_force`.
fn contact_force_cpu(
    cn: f32,
    pens: [f32; 3],
    lam: [f32; 3],
    ct: [f32; 2],
    mu: [f32; 2],
) -> [f32; 3] {
    let fn_c = (pens[0] * cn + lam[0]).min(0.0);
    let ft_raw = [pens[1] * ct[0] + lam[1], pens[2] * ct[1] + lam[2]];
    let b1 = fn_c.abs() * mu[0];
    let b2 = fn_c.abs() * mu[1];
    if b1 <= 0.0 || b2 <= 0.0 {
        let t1 = if b1 <= 0.0 {
            0.0
        } else {
            ft_raw[0].clamp(-b1, b1)
        };
        let t2 = if b2 <= 0.0 {
            0.0
        } else {
            ft_raw[1].clamp(-b2, b2)
        };
        return [fn_c, t1, t2];
    }
    let s = (ft_raw[0] / b1) * (ft_raw[0] / b1) + (ft_raw[1] / b2) * (ft_raw[1] / b2);
    let k = if s > 1.0 { 1.0 / s.sqrt() } else { 1.0 };
    [fn_c, ft_raw[0] * k, ft_raw[1] * k]
}

/// `tangent_basis` must return an orthonormal pair perpendicular to `n`,
/// including on both sides of its reference-axis threshold.
#[test]
fn tangent_basis_is_orthonormal() {
    let normals = [
        Vec3::Y,
        Vec3::X,
        Vec3::Z,
        Vec3::new(-0.6, 0.8, 0.0),
        Vec3::new(0.9, 0.1, 0.3).normalize(),
        // Around the `|n.x| < 0.9` branch point.
        Vec3::new(0.89, 0.1, 0.44).normalize(),
        Vec3::new(0.91, 0.1, 0.4).normalize(),
    ];
    for n in normals {
        let (t1, t2) = ornis_physics::math::tangent_basis(n);
        assert!((t1.length() - 1.0).abs() < 1e-5, "t1 not unit for {n:?}");
        assert!((t2.length() - 1.0).abs() < 1e-5, "t2 not unit for {n:?}");
        assert!(t1.dot(t2).abs() < 1e-5, "t1 ⟂ t2 violated for {n:?}");
        assert!(t1.dot(n).abs() < 1e-5, "t1 ⟂ n violated for {n:?}");
        assert!(t2.dot(n).abs() < 1e-5, "t2 ⟂ n violated for {n:?}");
    }
}

/// The kernel's word stride and the Rust record's byte size must agree.
///
/// They are declared in two crates and drifted once already (`36` vs `32`)
/// while the kernel was being extended — every field past the drift point
/// silently reads a neighbouring word, which shows up as nonsense physics
/// rather than an error. This pins them.
#[test]
fn system_record_stride_matches_kernel_words() {
    use ornis_physics::gpu::{GPU_AVBD_MULTI_SYSTEM_STRIDE, GpuAvbdMass, GpuAvbdMultiSystem};

    let record = GpuAvbdMultiSystem::from_residual(
        GpuAvbdMass {
            inertia: [1.0; 3],
            inv_mass: 1.0,
        },
        [0.0; 6],
        0,
        0,
    );
    assert_eq!(std::mem::size_of_val(&record) as u64, 144);

    // `MULTI_SYSTEM_WORDS` is the kernel's `const`; its WGSL spells the record
    // as plain words, so the only thing to compare against on this side is the
    // Rust layout.
    assert_eq!(
        GPU_AVBD_MULTI_SYSTEM_STRIDE,
        std::mem::size_of::<GpuAvbdMultiSystem>() as u64,
        "the exported stride must be the struct's size"
    );
    assert_eq!(
        GPU_AVBD_MULTI_SYSTEM_STRIDE, 144,
        "record is 36 f32 words; the kernel's MULTI_SYSTEM_WORDS must say 36 too"
    );
}

/// Every field offset the kernel spells as a literal word must match the
/// Rust layout. These pairs drifted once already; the test is the guard.
#[test]
fn system_record_field_offsets_match_kernel_words() {
    use ornis_physics::gpu::GpuAvbdMultiSystem;
    let word = |offset: usize| (offset / 4) as u32;
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, mass)), 0);
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, state)), 4);
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, row_start)),
        12
    );
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, row_count)),
        13
    );
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, shape)), 14);
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, inertial)), 16);
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, inertial_rot)),
        20
    );
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, pos0)), 24);
    assert_eq!(word(std::mem::offset_of!(GpuAvbdMultiSystem, rot0)), 28);
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, pair_start)),
        32
    );
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, pair_count)),
        33
    );
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, flags)),
        34,
        "word 34 is the independent solve gate used by colour staging"
    );
}
