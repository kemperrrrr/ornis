//! GPU gate for mesh normal modes (#152): a cube lit by one directional
//! light must shade its front face uniformly with `Flat` normals (one normal
//! per face, no interpolation) and with a visible gradient when the corner
//! normals are authored diagonals (`Imported`).
//!
//! The frame goes through the real pipeline: `Engine` lanes carry a
//! `MeshDesc::Custom` soup plus `MeshAttributes`, [`ornis_render::extract_render_data`]
//! converts it, and the converted rows are uploaded and drawn by
//! [`Renderer3D`]. The measurement is a color spread inside a central window
//! that lies fully on the front face, so it is backend independent (no exact
//! pixel golden).
//!
//! Skip contract: [`common::adapter_or_skip`] returns `None` without an
//! adapter (`ORNIS_REQUIRE_GPU=1` turns that into a failure, CI runs
//! lavapipe, macOS gates run Metal).

// The shared harness carries helpers this gate does not use.
#[allow(dead_code)]
use super::common;

use common::sized::{FrameSpec, render_and_readback};
use ornis_assets::scene::{
    LightDesc, MaterialDesc, MeshAttributes, MeshDesc, NormalMode, ShadowCast, TransformDesc,
};
use ornis_core::Engine;
use ornis_core::units::{Clamped01, LinearRgb};
use ornis_render::renderer::{InstanceData, MaterialIdx, upload_vertex_rows};
use ornis_render::{Renderer3D, extract_render_data};

/// Offscreen frame extent.
const W: u32 = 320;
/// Offscreen frame height.
const H: u32 = 180;
/// Read-back format: matches the composite output.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Half-side of the sampled window in pixels: the front face spans ~115 px,
/// so ±20 px stays well inside it.
const WINDOW: i32 = 20;
/// Per-channel spread a flat face may show (8-bit quantization only).
const FLAT_SPREAD: i32 = 4;
/// Minimum spread proving the imported frame interpolates across the face.
const SMOOTH_SPREAD: i32 = 6;
/// Model scale of the unit cube around the origin.
const CUBE_SCALE: f32 = 2.0;
/// Vertical field of view of the probe camera (degrees).
const FOV_DEGREES: f32 = 55.0;
/// Camera distance on +Z, looking at the origin.
const CAMERA_DISTANCE: f32 = 4.0;
/// Near clip distance.
const NEAR: f32 = 0.1;
/// Far clip distance.
const FAR: f32 = 100.0;
/// Direction toward the single directional light.
const LIGHT_DIRECTION: [f32; 3] = [0.3, 0.4, 1.0];
/// Light strength multiplier.
const LIGHT_INTENSITY: f32 = 3.0;
/// Ambient term so unlit faces stay visible but dark.
const AMBIENT: [f32; 3] = [0.02, 0.02, 0.03];

/// Frame spec (shared harness builds targets from it).
fn frame_spec() -> FrameSpec {
    FrameSpec {
        size: (W, H),
        format: FORMAT,
    }
}

/// Cube corner normals: the diagonal through each corner position.
fn corner_normals(positions: &[[f32; 3]]) -> Vec<[f32; 3]> {
    positions
        .iter()
        .map(|p| {
            glam::Vec3::new(p[0].signum(), p[1].signum(), p[2].signum())
                .normalize()
                .to_array()
        })
        .collect()
}

/// Renders the unit cube with `mode` and returns the read-back pixels.
///
/// `unit_box` duplicates vertices per face, so the corner normals are
/// assigned explicitly from the corner position: on the front face that is
/// exactly the welded cube's averaged diagonal, while `Flat` recomputes the
/// face normal. The sampled window never leaves that front face.
fn render_cube(device: &wgpu::Device, queue: &wgpu::Queue, mode: NormalMode) -> Vec<u8> {
    let cube = ornis_mesh_editor::MeshData::unit_box();
    let mut engine = Engine::new();
    let store = engine.world_mut().store_mut().expect("store");
    let entity = store.create_entity();
    store.insert(entity, TransformDesc::IDENTITY);
    store.insert(
        entity,
        MeshDesc::Custom {
            positions: cube.positions.clone(),
            indices: cube.indices.clone(),
        },
    );
    store.insert(
        entity,
        MaterialDesc::matte_units(LinearRgb::new([0.8; 3]), Clamped01::new(1.0)),
    );
    store.insert(
        entity,
        MeshAttributes {
            normal_mode: mode,
            normals: Some(corner_normals(&cube.positions)),
            ..Default::default()
        },
    );
    let upload = extract_render_data(engine.world().store().expect("store"));
    let entry = &upload.custom_meshes[0];
    let renderer = Renderer3D::new(device, &frame_spec().surface_config(), 1);
    renderer.upload_materials(device, queue, &upload.materials);
    let model = glam::Mat4::from_scale(glam::Vec3::splat(CUBE_SCALE));
    renderer.upload_instances(
        device,
        queue,
        &[InstanceData {
            model_matrix: model,
            normal_matrix: model.inverse().transpose(),
            material_index: MaterialIdx::from_raw(0),
        }],
    );
    let mesh = upload_vertex_rows(device, &entry.vertices, &entry.indices).expect("rows valid");
    let eye = glam::Vec3::new(0.0, 0.0, CAMERA_DISTANCE);
    let view = glam::camera::rh::view::look_at_mat4(eye, glam::Vec3::ZERO, glam::Vec3::Y);
    let proj = glam::camera::rh::proj::directx::perspective(
        FOV_DEGREES.to_radians(),
        W as f32 / H as f32,
        NEAR,
        FAR,
    );
    renderer.set_camera(queue, &(proj * view).to_cols_array_2d(), eye.to_array());
    let light = LightDesc::directional_units(
        LIGHT_DIRECTION,
        LIGHT_INTENSITY,
        LinearRgb::new([1.0; 3]),
        ShadowCast::Disabled,
    )
    .expect("non-zero direction");
    renderer.set_lights(queue, AMBIENT, &[light]);
    render_and_readback(device, queue, &frame_spec(), |encoder, target| {
        renderer.render_scene(device, queue, encoder, target, &mesh, 1);
    })
}

/// Largest per-channel `max - min` inside the central window.
fn window_spread(pixels: &[u8]) -> i32 {
    let mut min = [255i32; 3];
    let mut max = [0i32; 3];
    for y in (H as i32 / 2 - WINDOW)..(H as i32 / 2 + WINDOW) {
        for x in (W as i32 / 2 - WINDOW)..(W as i32 / 2 + WINDOW) {
            let at = 4 * (y as usize * W as usize + x as usize);
            for channel in 0..3 {
                let value = i32::from(pixels[at + channel]);
                min[channel] = min[channel].min(value);
                max[channel] = max[channel].max(value);
            }
        }
    }
    (0..3)
        .map(|channel| max[channel] - min[channel])
        .max()
        .unwrap_or(0)
}

#[test]
fn flat_cube_shades_per_face_while_imported_normals_interpolate() {
    let Some((_, device, queue)) = common::adapter_or_skip() else {
        return;
    };
    let flat = render_cube(&device, &queue, NormalMode::Flat);
    let imported = render_cube(&device, &queue, NormalMode::Imported);
    let flat_spread = window_spread(&flat);
    let imported_spread = window_spread(&imported);
    eprintln!("normal modes probe: flat={flat_spread} imported={imported_spread}");
    assert!(
        flat_spread <= FLAT_SPREAD,
        "flat front face is not uniform: spread {flat_spread} > {FLAT_SPREAD}"
    );
    assert!(
        imported_spread >= SMOOTH_SPREAD,
        "imported front face does not interpolate: spread {imported_spread} < {SMOOTH_SPREAD}"
    );
}
