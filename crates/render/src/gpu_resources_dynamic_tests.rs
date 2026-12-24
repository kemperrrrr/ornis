//! Dynamic textures bound into a material and drawn by the native textured
//! submit path: the rendered frame must show a partial update.

use super::textured_tests::{pixels, setup};
use super::*;
use ornis_assets::material_images::{MaterialImages, MaterialRenderTargets};
use ornis_assets::scene::RenderTextureId;
use ornis_core::Engine;
use ornis_texture::{CpuImage, TextureImage};

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn solid(width: u32, height: u32, color: [u8; 4]) -> CpuImage {
    let pixels = color
        .iter()
        .copied()
        .cycle()
        .take((width * height * 4) as usize);
    CpuImage::from_rgba8(width, height, pixels.collect()).expect("image")
}

fn name(value: &str) -> RenderTextureId {
    RenderTextureId::new(value).expect("name")
}

/// Runs `action` on the textured material state of `engine`.
fn with_materials<T>(engine: &Engine, action: impl FnOnce(&GpuTexturedMaterials) -> T) -> T {
    action(
        engine
            .world()
            .resources()
            .get::<GpuTexturedMaterials>()
            .expect("textured materials installed"),
    )
}

/// Points the emissive slot of `entity` at the texture named `texture`.
fn bind_emissive(engine: &mut Engine, entity: ornis_core::Entity, texture: &str) {
    engine.world_mut().store_mut().unwrap().insert(
        entity,
        MaterialImages {
            render_targets: MaterialRenderTargets {
                emissive: Some(name(texture)),
                ..Default::default()
            },
            ..Default::default()
        },
    );
}

/// Texels of the frame that are clearly `channel`-dominant.
fn dominant(frame: &[u8], channel: usize) -> usize {
    frame
        .chunks_exact(4)
        .filter(|texel| {
            (0..3)
                .filter(|other| *other != channel)
                .all(|other| texel[channel] > texel[other].saturating_add(20))
        })
        .count()
}

/// Pixel columns of the quad whose samples come from one left-half texel
/// only: `37` from texel `x = 0` and `40` from texel `x = 1`.
const UPDATED_COLUMNS: [usize; 2] = [37, 40];

/// Texels of `column` over the rows the quad covers (`24..=39`).
fn column(frame: &[u8], column: usize) -> impl Iterator<Item = &[u8]> {
    frame
        .chunks_exact(64 * 4)
        .skip(24)
        .take(16)
        .map(move |row| &row[column * 4..column * 4 + 4])
}

/// Green-dominant texels in the left part of the textured quad, which sits
/// right of the frame centre.
fn green_left(frame: &[u8]) -> usize {
    frame
        .chunks_exact(64 * 4)
        .flat_map(|row| row[33 * 4..48 * 4].chunks_exact(4))
        .filter(|texel| {
            texel[1] > texel[0].saturating_add(20) && texel[1] > texel[2].saturating_add(20)
        })
        .count()
}

/// Texels of the quad that sample only the right half of the texture, which
/// a partial update of its left half must leave alone.
///
/// The quad (`add_mesh` at `x = 1`, world `x` in `0.3..=1.7`) spans pixel
/// columns `35..=50` of the 64-wide frame under
/// `OrbitCamera::looking_at((0, 0, 5), ZERO)` (fov 60 degrees), and the
/// texture seam `u = 0.5` projects to `x = 43.1`. Material slots sample
/// with the renderer's shared linear `Repeat` sampler, not the per-texture
/// filter, so two bands blend across texel borders: the seam
/// (`u * 4` within 0.5 of 2, columns `41..=44`) and the quad's right edge,
/// where `Repeat` wraps to the updated left column (`u * 4 > 3.5`,
/// columns `49..=50`). Columns `45..=48` (`u * 4` in `2.62..=3.40`) blend
/// only right-half texels. Likewise columns `37` and `40` (`u * 4` =
/// `0.56` and `1.33`) sit within half a texel of the centres of texels
/// `x = 0` and `x = 1`, so each is green-dominant only when that texel was
/// updated.
fn unchanged_right(frame: &[u8]) -> Vec<[u8; 4]> {
    frame
        .chunks_exact(64 * 4)
        .flat_map(|row| row[45 * 4..49 * 4].chunks_exact(4))
        .map(|texel| [texel[0], texel[1], texel[2], texel[3]])
        .collect()
}

fn submit(engine: &Engine) {
    RenderSubmit.run(engine.world().resources());
    assert_eq!(
        with_materials(engine, GpuTexturedMaterials::last_error),
        None
    );
}

#[test]
fn a_partial_update_of_a_dynamic_texture_reaches_the_next_frame() {
    let Some((device, queue)) = crate::try_headless_device() else {
        assert!(
            !crate::gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu adapter is available"
        );
        return;
    };
    let (mut engine, entity) = setup(&device, &queue, false);
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .insert(entity, MaterialDesc::Unlit { color: [3.0; 3] });
    bind_emissive(&mut engine, entity, "fog");
    // Spread the UVs over the whole texture so the left and right halves of
    // the quad sample different texels.
    engine.world_mut().store_mut().unwrap().insert(
        entity,
        ornis_assets::scene::MeshAttributes {
            normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
            uvs: Some(vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]),
            tangents: Some(vec![[1.0, 0.0, 0.0, 1.0]; 4]),
            ..Default::default()
        },
    );
    let fog = name("fog");
    with_materials(&engine, |state| {
        state
            .create_dynamic_texture(
                &device,
                &queue,
                fog.clone(),
                [4, 4],
                crate::textures::TextureRole::Emissive,
                wgpu::FilterMode::Nearest,
            )
            .expect("create")
    });
    with_materials(&engine, |state| {
        state.write_dynamic_texture_all(&queue, &fog, &solid(4, 4, RED))
    })
    .expect("fill");
    submit(&engine);
    let red = pixels(&engine, &device, &queue);
    let red_count = dominant(&red, 0);
    assert!(red_count > 0, "the dynamic texture reaches the frame");

    // Partial update: only the left half of the texture turns green.
    with_materials(&engine, |state| {
        state.write_dynamic_texture(&queue, &fog, [0, 0], &solid(2, 4, GREEN))
    })
    .expect("update");
    submit(&engine);
    let green = pixels(&engine, &device, &queue);
    assert!(green_left(&green) > 0, "the update reaches the next frame");
    for updated in UPDATED_COLUMNS {
        assert!(
            column(&green, updated)
                .all(|t| t[1] > t[0].saturating_add(20) && t[1] > t[2].saturating_add(20)),
            "column {updated} samples an updated left-half texel and is green"
        );
    }
    let right_before = unchanged_right(&red);
    assert!(
        right_before.iter().any(|t| t[0] > t[1].saturating_add(20)),
        "the right half of the texture is red before the update"
    );
    assert_eq!(
        unchanged_right(&green),
        right_before,
        "the right half, outside the updated rectangle, is unchanged"
    );
    assert_eq!(green_left(&red), 0, "no green before the update");

    // Another material image comes and goes, so the refresh uploads and
    // evicts; the dynamic texture and its binding survive.
    let other = {
        let store = engine.world_mut().store_mut().unwrap();
        let other = store.create_entity();
        store.insert(
            other,
            MaterialImages {
                base_color: Some(TextureImage::Rgba8(solid(2, 2, BLUE))),
                ..Default::default()
            },
        );
        other
    };
    submit(&engine);
    engine
        .world_mut()
        .store_mut()
        .unwrap()
        .destroy_entity(other);
    submit(&engine);
    with_materials(&engine, |state| {
        state.write_dynamic_texture(&queue, &fog, [1, 1], &solid(2, 2, BLUE))
    })
    .expect("write after eviction");
    submit(&engine);
    let after = pixels(&engine, &device, &queue);
    assert!(dominant(&after, 1) > 0, "green survives eviction");

    // Released: the slot falls back and the name is free again.
    with_materials(&engine, |state| state.remove_dynamic_texture(&fog)).expect("release");
    submit(&engine);
    let released = pixels(&engine, &device, &queue);
    assert_eq!(dominant(&released, 1), 0, "released texture is not sampled");
    assert_eq!(
        with_materials(&engine, |state| state.write_dynamic_texture_all(
            &queue,
            &fog,
            &solid(4, 4, RED)
        )),
        Err(crate::textures::DynamicTextureError::UnknownName(
            fog.clone()
        ))
    );
}

/// Uploads one material naming `fog` in its emissive slot and returns the
/// handle the material table bound to that slot.
fn bound_emissive(
    state: &mut TexturedMaterials,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    images: &[Option<MaterialImages>],
) -> Option<crate::textures::TextureHandle> {
    refresh_uploaded_images(state, device, queue, images, &[]).expect("refresh");
    state.table[0].and_then(|set| set.emissive)
}

#[test]
fn material_binding_follows_the_dynamic_texture_through_eviction_and_release() {
    let Some((device, queue)) = crate::try_headless_device() else {
        return;
    };
    let fog = name("fog");
    let named = [Some(MaterialImages {
        render_targets: MaterialRenderTargets {
            emissive: Some(fog.clone()),
            ..Default::default()
        },
        ..Default::default()
    })];
    let mut state = TexturedMaterials::default();
    // Before creation the name resolves to nothing.
    assert_eq!(bound_emissive(&mut state, &device, &queue, &named), None);

    // A plain image in front of the dynamic texture: dropping it later
    // renumbers the dynamic entry.
    let plain = Some(MaterialImages {
        base_color: Some(TextureImage::Rgba8(solid(2, 2, BLUE))),
        ..Default::default()
    });
    refresh_uploaded_images(
        &mut state,
        &device,
        &queue,
        std::slice::from_ref(&plain),
        &[],
    )
    .expect("refresh");
    assert_eq!(state.cache.textures().len(), 1);

    let texture = state
        .cache
        .textures_mut()
        .create_dynamic(
            &device,
            &queue,
            [4, 4],
            crate::textures::TextureRole::Emissive,
            wgpu::FilterMode::Nearest,
        )
        .expect("create");
    state.dynamics.ensure_free(&fog).expect("free name");
    state.dynamics.insert(fog.clone(), texture);
    assert_eq!(
        state.dynamics.ensure_free(&fog),
        Err(crate::textures::DynamicTextureError::NameTaken(fog.clone()))
    );
    let both = [named[0].clone(), plain.clone()];
    refresh_uploaded_images(&mut state, &device, &queue, &both, &[]).expect("refresh");
    assert_eq!(state.cache.textures().len(), 2);
    let first = state.table[0].and_then(|set| set.emissive).expect("bound");
    assert_eq!(first, crate::textures::TextureHandle::from_raw(1));
    assert_eq!(state.cache.textures().dynamic_handle(texture), Some(first));

    // Drop the plain image: the next refresh evicts it.
    refresh_uploaded_images(&mut state, &device, &queue, &named, &[]).expect("refresh");
    let after = state.table[0]
        .and_then(|set| set.emissive)
        .expect("still bound");
    assert_eq!(
        state.cache.textures().len(),
        1,
        "the plain image is evicted"
    );
    assert_ne!(after, first, "eviction renumbered the dynamic entry");
    let live = state
        .cache
        .textures()
        .dynamic_handle(texture)
        .expect("dynamic texture kept");
    assert_eq!(after, live, "the table holds the current handle");
    let entry = state.cache.textures().get(live).expect("entry");
    assert_eq!(entry.role, crate::textures::TextureRole::Emissive);

    // Writes through the name land in the kept texture.
    state
        .cache
        .textures_mut()
        .write_dynamic_all(&queue, texture, &solid(4, 4, GREEN))
        .expect("write");

    state
        .dynamics
        .remove(state.cache.textures_mut(), &fog)
        .expect("release");
    assert_eq!(bound_emissive(&mut state, &device, &queue, &named), None);
    assert_eq!(
        state.dynamics.get(&fog),
        Err(crate::textures::DynamicTextureError::UnknownName(fog))
    );
}
