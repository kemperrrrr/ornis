//! Tests for [`super::shadow_views`] and [`super::probe_views`]: every
//! volume equals the renderer's own projection and queries match the
//! linear scan (#239).

use glam::{Mat4, Vec3};
use ornis_assets::LightDesc;
use ornis_assets::scene::ShadowCast;
use ornis_core::{Degrees, Meters, UnitVec3};

use crate::camera::Frustum;
use crate::ibl::CubeFace;
use crate::renderer::{CsmCamera, csm_cascade_vps};

use super::tests::linear_frustum_visible;
use super::views::{CsmFrame, LightShadowViews, ShadowRig, VisibilityVolume};
use super::{CullBvh, probe_views, shadow_views};

/// 17×17 grid of `0.8 m` spheres at a `5 m` pitch on `y = 0` (±40 m).
fn caster_grid() -> Vec<(Vec3, f32)> {
    (0..17 * 17)
        .map(|i| {
            let x = (i % 17) as f32 * 5.0 - 40.0;
            let z = (i / 17) as f32 * 5.0 - 40.0;
            (Vec3::new(x, 0.0, z), 0.8)
        })
        .collect()
}

/// Linear reference for any [`VisibilityVolume`].
fn linear_volume(spheres: &[(Vec3, f32)], volume: &VisibilityVolume) -> Vec<u32> {
    match volume {
        VisibilityVolume::Frustum(frustum) => linear_frustum_visible(spheres, frustum),
        VisibilityVolume::Sphere { center, radius } => (0..spheres.len() as u32)
            .filter(|&slot| {
                let (c, r) = spheres[slot as usize];
                super::bounds::sphere_overlaps_query(c, r, *center, *radius)
            })
            .collect(),
    }
}

/// Asserts the tree answers `frustum` like the linear scan; returns the result.
fn frustum_parity(bvh: &CullBvh, spheres: &[(Vec3, f32)], frustum: &Frustum) -> Vec<u32> {
    let visible = bvh.query_frustum(frustum);
    assert_eq!(visible, linear_frustum_visible(spheres, frustum));
    visible
}

/// Frustum of a renderer view-projection array.
fn renderer_frustum(cols: &[[f32; 4]; 4]) -> Frustum {
    Frustum::from_view_proj(&Mat4::from_cols_array_2d(cols))
}

/// Camera at `(0, 6, 30)` looking down the `-Z` axis, 0.1–150 m.
fn csm_frame() -> CsmFrame {
    let (eye, target) = (Vec3::new(0.0, 6.0, 30.0), Vec3::new(0.0, 0.0, -10.0));
    let view = glam::camera::rh::view::look_at_mat4(eye, target, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(1.0, 16.0 / 9.0, 0.1, 150.0);
    let forward = (target - eye).normalize();
    CsmFrame {
        inv_view_proj: (proj * view).inverse().to_cols_array_2d(),
        camera: CsmCamera {
            near: 0.1,
            far: 150.0,
            forward: forward.to_array(),
        },
        reverse_z: false,
        infinite_far: false,
    }
}

/// Mostly vertical unit direction toward the sun.
fn sun_dir() -> UnitVec3 {
    UnitVec3::normalize(Vec3::new(0.2, 1.0, 0.1)).expect("non-zero")
}

/// Shadowed (or not) directional light toward [`sun_dir`].
fn sun(shadow: ShadowCast) -> LightDesc {
    LightDesc::Directional {
        direction: sun_dir(),
        intensity: 1.0,
        color: [1.0; 3],
        shadow,
    }
}

#[test]
fn directional_volumes_equal_the_renderer_projections() {
    let spheres = caster_grid();
    let bvh = CullBvh::from_spheres(&spheres);
    let to_light = sun_dir();

    let legacy = shadow_views::directional(to_light);
    let renderer = renderer_frustum(&crate::renderer::dir_shadow_vp(to_light.get()));
    assert_eq!(legacy.planes(), renderer.planes());
    let legacy_hits = frustum_parity(&bvh, &spheres, &legacy);

    let bounds = ([-40.0, -1.0, -40.0], [40.0, 1.0, 40.0]);
    let fitted = shadow_views::directional_fitted(to_light, bounds);
    let (center, half) = crate::renderer::shadow_fit_for_bounds(bounds.0, bounds.1);
    let fitted_vp = crate::renderer::dir_shadow_vp_fitted(to_light.get(), center, half);
    assert_eq!(fitted.planes(), renderer_frustum(&fitted_vp).planes());
    let fitted_hits = frustum_parity(&bvh, &spheres, &fitted);
    // The renderer fits a ±max-half-extent box in light space, so a tilted
    // sun clips the far corners of a square scene; only the reach grows.
    assert!(fitted_hits.len() > legacy_hits.len());

    let nan = shadow_views::directional_fitted(to_light, ([f32::NAN; 3], [1.0; 3]));
    frustum_parity(&bvh, &spheres, &nan);
}

#[test]
fn cascades_equal_build_csm_and_reach_beyond_the_legacy_box() {
    let spheres = caster_grid();
    let bvh = CullBvh::from_spheres(&spheres);
    let frame = csm_frame();
    let to_light = sun_dir();
    let casters = Some(([-40.0, -1.0, -40.0], [40.0, 1.0, 40.0]));

    let cascades = shadow_views::cascades(&frame, to_light, casters).expect("camera fits");
    let vps = csm_cascade_vps(frame.inv_view_proj, frame.camera, to_light.get(), casters);
    let vps = vps.expect("camera fits");
    let mut covered = Vec::new();
    for (cascade, vp) in cascades.iter().zip(&vps) {
        assert_eq!(cascade.planes(), renderer_frustum(vp).planes());
        covered.extend(frustum_parity(&bvh, &spheres, cascade));
    }
    covered.sort_unstable();
    covered.dedup();
    // The far grid row (z = -40) sits 70 m ahead of the camera: inside the
    // cascades, outside the legacy ±12 m box (#239 R-03).
    let mut far_row = 0..17_u32;
    assert!(
        far_row
            .clone()
            .all(|slot| covered.binary_search(&slot).is_ok())
    );
    let legacy = bvh.query_frustum(&shadow_views::directional(to_light));
    assert!(far_row.all(|slot| legacy.binary_search(&slot).is_err()));

    let degenerate = CsmFrame {
        camera: CsmCamera {
            far: 0.0,
            ..frame.camera
        },
        ..frame
    };
    assert!(shadow_views::cascades(&degenerate, to_light, casters).is_none());
}

#[test]
fn for_lights_gives_cascades_to_the_csm_owner_only() {
    let rig = ShadowRig {
        scene_bounds: Some(([-40.0, -1.0, -40.0], [40.0, 1.0, 40.0])),
        csm: Some(csm_frame()),
        csm_casters: None,
    };
    let lights = [
        sun(ShadowCast::Disabled),
        sun(ShadowCast::Enabled),
        sun(ShadowCast::Enabled),
    ];
    let views = shadow_views::for_lights(&lights, &rig);
    assert!(views[0].is_none());
    assert!(matches!(views[1], Some(LightShadowViews::Cascades(_))));
    assert!(matches!(views[2], Some(LightShadowViews::Directional(_))));
    assert!(shadow_views::for_light(&lights[0], &rig).is_none());

    let no_csm = ShadowRig { csm: None, ..rig };
    let fitted_views = shadow_views::for_light(&lights[1], &no_csm);
    let Some(LightShadowViews::Directional(fitted)) = fitted_views else {
        panic!("directional light without CSM yields one fitted map");
    };
    let to_light = sun_dir();
    let expected =
        shadow_views::directional_fitted(to_light, ([-40.0, -1.0, -40.0], [40.0, 1.0, 40.0]));
    assert_eq!(fitted.planes(), expected.planes());
}

#[test]
fn spot_and_point_volumes_match_the_renderer_and_the_linear_scan() {
    let spheres = caster_grid();
    let bvh = CullBvh::from_spheres(&spheres);
    let position = Vec3::new(0.0, 8.0, 0.0);
    let down = UnitVec3::normalize(Vec3::NEG_Y).expect("non-zero");

    let cone_volume = shadow_views::spot(position, down, Degrees::new(35.0), Meters::new(30.0));
    let VisibilityVolume::Frustum(cone) = cone_volume else {
        panic!("a 35° spot keeps its perspective frustum");
    };
    let renderer = crate::renderer::spot_shadow_vp(position.to_array(), Vec3::NEG_Y, 35.0, 30.0);
    assert_eq!(cone.planes(), renderer_frustum(&renderer).planes());
    frustum_parity(&bvh, &spheres, &cone);
    for wide in [120.0, 90.0, f32::NAN] {
        let volume = shadow_views::spot(position, down, Degrees::new(wide), Meters::new(30.0));
        let is_range = matches!(volume, VisibilityVolume::Sphere { .. });
        assert!(is_range, "{wide}° falls back to the range");
        assert_eq!(bvh.query_volume(&volume), linear_volume(&spheres, &volume));
    }

    let range = shadow_views::point_range(position, Meters::new(20.0));
    let in_range = bvh.query_volume(&range);
    assert_eq!(in_range, linear_volume(&spheres, &range));
    let point_faces = shadow_views::point_all_faces(position, Meters::new(20.0));
    for (face, frustum) in CubeFace::ALL.iter().zip(point_faces) {
        let renderer =
            crate::renderer::point_cube_face_vp(position.to_array(), 20.0, *face as usize);
        assert_eq!(frustum.planes(), renderer_frustum(&renderer).planes());
        let single = shadow_views::point_face(position, Meters::new(20.0), *face);
        assert_eq!(single.planes(), frustum.planes());
        frustum_parity(&bvh, &spheres, &frustum);
    }
}

#[test]
fn probe_volumes_match_the_linear_scan() {
    let spheres = caster_grid();
    let bvh = CullBvh::from_spheres(&spheres);
    let probe = Vec3::new(3.0, 1.0, -2.0);
    let influence = probe_views::influence_sphere(probe, Meters::new(9.0));
    assert_eq!(
        bvh.query_volume(&influence),
        linear_volume(&spheres, &influence)
    );

    let faces = probe_views::all_cube_faces(probe, Meters::new(0.1), Meters::new(30.0));
    for (face, frustum) in CubeFace::ALL.iter().zip(&faces) {
        frustum_parity(&bvh, &spheres, frustum);
        let single = probe_views::cube_face(probe, Meters::new(0.1), Meters::new(30.0), *face);
        assert_eq!(single.planes(), frustum.planes());
    }
    // An inverted depth range clamps to a valid frustum instead of NaN planes.
    let clamped = probe_views::cube_face(
        probe,
        Meters::new(5.0),
        Meters::new(1.0),
        CubeFace::NegativeY,
    );
    assert!(clamped.planes().iter().all(|plane| plane.is_finite()));
}

#[test]
fn lists_sphere_is_the_linear_reference_of_every_volume_kind() {
    let mut spheres = caster_grid();
    spheres.push((Vec3::new(f32::NAN, 0.0, 0.0), 1.0));
    spheres.push((Vec3::new(3.0, 0.0, 3.0), -1.0));
    let eye = Vec3::new(0.0, 30.0, 45.0);
    let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(0.9, 1.5, 0.5, 120.0);
    let volumes = [
        VisibilityVolume::from_view_proj(&(proj * view)),
        VisibilityVolume::sphere(Vec3::new(10.0, 0.0, -5.0), Meters::new(12.0)),
        VisibilityVolume::sphere(Vec3::new(500.0, 0.0, 0.0), Meters::new(1.0)),
    ];
    let bvh = CullBvh::from_spheres(&spheres);
    for volume in &volumes {
        let listed: Vec<u32> = (0..spheres.len() as u32)
            .filter(|&slot| {
                let (center, radius) = spheres[slot as usize];
                volume.lists_sphere(center, radius)
            })
            .collect();
        assert_eq!(listed, linear_volume(&spheres, volume), "{volume:?}");
        assert_eq!(bvh.query_volume(volume), listed, "{volume:?}");
    }
}
