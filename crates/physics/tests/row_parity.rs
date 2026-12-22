//! Parity gates for tangent frames and the staged system-record layout.
//!
//! Production CPU/kernel `contact_force` parity lives in AVBD's internal
//! `contact_scene_tests`, where the private production function is directly
//! callable. Translated-WGSL behaviour is exercised end-to-end by
//! `gpu_batches`; this integration test pins the public layout and tangent
//! contract without exporting test-only helpers from the physics crate.

#![cfg(feature = "gpu")]

use glam::Vec3;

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
    assert_eq!(std::mem::size_of_val(&record) as u64, 160);

    // `MULTI_SYSTEM_WORDS` is the kernel's `const`; its WGSL spells the record
    // as plain words, so the only thing to compare against on this side is the
    // Rust layout.
    assert_eq!(
        GPU_AVBD_MULTI_SYSTEM_STRIDE,
        std::mem::size_of::<GpuAvbdMultiSystem>() as u64,
        "the exported stride must be the struct's size"
    );
    assert_eq!(
        GPU_AVBD_MULTI_SYSTEM_STRIDE, 160,
        "record is 40 f32 words; the kernel's MULTI_SYSTEM_WORDS must say 40 too"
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
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, joint_start)),
        36,
        "word 36 is the first entry of the body's joint CSR range"
    );
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, joint_count)),
        37
    );
    assert_eq!(
        word(std::mem::offset_of!(GpuAvbdMultiSystem, pad)),
        38,
        "word 38 is dof_kind: the record keeps its 40 words"
    );
}

/// The count uniform is the 8-word layout (#350): Rust stages eight `u32`
/// slots and the generated kernel declares exactly eight fields.
///
/// The element region is empty in M0, but its slots are part of the ABI so the
/// layout does not move again when elements land.
#[test]
fn count_uniform_is_eight_u32_words() {
    use ornis_physics::gpu::{GpuAvbdMass, GpuAvbdMultiSystem, avbd_multi_wgsl};

    let mass = GpuAvbdMass {
        inertia: [1.0; 3],
        inv_mass: 1.0,
    };
    let rigid = GpuAvbdMultiSystem::from_residual(mass, [0.0; 6], 0, 0);
    assert!(!rigid.is_particle());
    assert_eq!(rigid.pad[0], 0.0, "rigid records keep dof_kind = RIGID");
    let particle = GpuAvbdMultiSystem::from_particle(1.0, 0.5, [0.0; 3], [0.0; 3], [0.0; 3]);
    assert!(particle.is_particle());
    assert_eq!(particle.pad[0], 1.0, "particle records set dof_kind");
    assert_eq!(
        std::mem::size_of::<GpuAvbdMultiSystem>(),
        160,
        "dof_kind reuses pad[0]; the record must not grow"
    );
    let wgsl = avbd_multi_wgsl();
    for field in 0..8 {
        assert!(
            wgsl.contains(&format!("f{field}_: u32")),
            "count uniform word {field}"
        );
    }
    assert!(!wgsl.contains("f8_"), "the count uniform is 8 words");
}
