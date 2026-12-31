//! The bench frame helpers both custom benches share: the headless
//! device gate and one timed frame over a batch mesh.

use std::time::{Duration, Instant};

use glam::Mat4;
use ornis_render::{CustomGbufferDraw, Mesh, Renderer3D};

use super::report::{Sample, Writes};
use super::scene::EYE;
use super::stamps::{Stamps, timed_passes};
use super::{SCENES_ENV, submit_and_wait};

/// The bench headless device, unless the `SCENES_ENV` filter names
/// other scenes (an empty filter admits every scene).
pub(super) fn bench_headless(scene: &str) -> Option<(wgpu::Device, wgpu::Queue)> {
    let filter = std::env::var(SCENES_ENV).unwrap_or_default();
    if !filter.is_empty() && !filter.split(',').any(|name| name == scene) {
        println!("frame ab {scene}: skipped by {SCENES_ENV}={filter}");
        return None;
    }
    let Some(pair) = ornis_render::try_profile_headless_device() else {
        println!("SKIP frame ab {scene}: no wgpu adapter");
        return None;
    };
    Some(pair)
}

/// One timed frame over `batch`: the camera, the customs' prepasses
/// and g-buffer encode, the shadows encode, then the timed
/// submissions into the sample (`upload` and `clock` span the
/// caller's staging).
#[allow(clippy::too_many_arguments)]
pub(super) fn timed_sample(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Renderer3D,
    stamps: Option<&Stamps>,
    view_proj: Mat4,
    batch: &Mesh,
    customs: &[CustomGbufferDraw<'_>],
    upload: Duration,
    clock: Instant,
) -> Sample {
    renderer.set_camera(queue, &view_proj.to_cols_array_2d(), EYE);
    let mut gbuffer = device.create_command_encoder(&Default::default());
    let targets = renderer.profile_gbuffer_targets();
    timed_passes(stamps, &mut gbuffer, 0, |encoder| {
        renderer.render_custom_prepasses(device, encoder, customs);
        renderer.render_gbuffer_with_custom(device, encoder, &targets, batch, 0, customs);
    });
    let mut shadows = device.create_command_encoder(&Default::default());
    timed_passes(stamps, &mut shadows, 1, |encoder| {
        renderer.render_shadows_with_custom(device, encoder, batch, 0, customs);
    });
    let cpu = clock.elapsed();
    if let Some(stamps) = stamps {
        stamps.resolve(&mut shadows);
    }
    let gbuffer = submit_and_wait(device, queue, gbuffer);
    let shadows = submit_and_wait(device, queue, shadows);
    let gpu = stamps.map_or([None; 2], |stamps| stamps.read(device, queue));
    Sample {
        cpu,
        upload,
        writes: Writes { calls: 0, bytes: 0 },
        gbuffer,
        shadows,
        gpu,
    }
}
