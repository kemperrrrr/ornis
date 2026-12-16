//! The reference's LOD verdict against the kernel's own, built for the
//! host: the same sums in the same order, the same lean toward keeping.

use glam::{Mat4, Quat, Vec3};
use ornis_assets::cluster_dag::{ClusterLod, LodSphere};
use ornis_gpu_cluster_lod as kernel;

use super::{LodView, draws};

/// Pixels per unit at distance one over the threshold of the test views.
const LOD_SCALE: f32 = 100.0;

/// The kernel's upper 3×4 of `model`.
fn kernel_model(model: &Mat4) -> kernel::Model {
    let column = |axis: glam::Vec4| (axis.x, axis.y, axis.z);
    kernel::Model {
        x: column(model.x_axis),
        y: column(model.y_axis),
        z: column(model.z_axis),
        w: column(model.w_axis),
    }
}

/// The kernel's sphere of `sphere`, a root's infinite parent error as the
/// GPU record's `-1`.
fn kernel_sphere(sphere: &LodSphere) -> kernel::Sphere {
    let [x, y, z] = sphere.center;
    let error = if sphere.error.is_infinite() {
        ornis_assets::cluster_dag::GPU_ROOT_ERROR
    } else {
        sphere.error
    };
    kernel::Sphere {
        center: (x, y, z),
        radius: sphere.radius,
        error,
    }
}

/// Whether the kernel draws `lod` under `model` from `eye`.
fn kernel_draws(model: &Mat4, lod: &ClusterLod, eye: Vec3) -> bool {
    let bounds = kernel::LodBounds {
        own: kernel_sphere(&lod.own),
        parent: kernel_sphere(&lod.parent),
    };
    let view = kernel::LodView {
        eye: (eye.x, eye.y, eye.z),
        lod_scale: LOD_SCALE,
    };
    kernel::cut_miss(kernel_model(model), bounds, view) == 0.0
}

/// A sphere of `radius` around `center` with `error`.
fn sphere(center: [f32; 3], radius: f32, error: f32) -> LodSphere {
    LodSphere {
        center,
        radius,
        error,
    }
}

/// Eyes swept across the threshold of a group's sphere (and far past
/// it), instances near and far from the origin, rotated and scaled: the
/// reference draws a cluster exactly when the kernel does — around the
/// threshold too, where both lean toward keeping the group at both
/// levels.
#[test]
fn the_reference_draws_what_the_kernel_draws() {
    let group = sphere([0.2, -0.1, 0.3], 1.0, 0.04);
    let sibling = ClusterLod {
        own: sphere([0.1, 0.0, 0.2], 0.5, 0.01),
        parent: group,
    };
    let produced = ClusterLod {
        own: group,
        parent: sphere([0.0, 0.0, 0.0], 2.0, f32::INFINITY),
    };
    let rotation = Quat::from_axis_angle(Vec3::new(1.0, 2.0, -0.5).normalize(), 0.7);
    let models = [
        Mat4::IDENTITY,
        Mat4::from_scale_rotation_translation(
            Vec3::splat(1.5),
            rotation,
            Vec3::new(1.0e4, 3.0, -2.0),
        ),
    ];
    let (mut both, mut compared) = (0_usize, 0_usize);
    for model in &models {
        let centre = model.transform_point3(Vec3::from(group.center));
        for step in 0..400 {
            let eye = centre + Vec3::new(0.3, 0.4, 1.0).normalize() * (0.5 + step as f32 * 0.02);
            let view = LodView {
                eye,
                lod_scale: LOD_SCALE,
            };
            for lod in [&sibling, &produced] {
                assert_eq!(
                    draws(model, lod, view, 0.0),
                    kernel_draws(model, lod, eye),
                    "eye {eye}, {lod:?}"
                );
                compared += 1;
            }
            both += usize::from(
                draws(model, &sibling, view, 0.0) && draws(model, &produced, view, 0.0),
            );
        }
    }
    assert_eq!(compared, models.len() * 800, "every pair compared");
    // The band is a share of every term the margin sums, the eye's and the
    // translation's included: 10⁴ m out it spans a few steps of the sweep.
    assert!(
        both > 0 && both * 10 < compared / 2,
        "the levels overlap around the threshold only ({both})"
    );
}
