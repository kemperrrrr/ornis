//! Shelf packing and light-request construction for the shadow atlas.
//!
//! Kept beside [`super`] so the planner file stays inside the module-length
//! cap. The shelf walks left to right and opens a new row when the next
//! tile does not fit.

use ornis_assets::scene::LightDesc;

use super::{
    ATLAS_GUTTER, AtlasCaster, AtlasMemory, AtlasRect, AtlasRequest, AtlasStats, AtlasTile,
    DISTANCE_FLOOR_M, Remembered, SizedRequest,
};

/// FNV-1a offset basis.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a prime.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
/// Half the viewport height turns an angular radius into pixels.
const SCREEN_HALF: f32 = 0.5;
/// Screen radius that, with [`DIRECTIONAL_INTENSITY`], lands on a 1024 tile.
const DIRECTIONAL_SCREEN_PX: f32 = 40.0;
/// Intensity paired with [`DIRECTIONAL_SCREEN_PX`] for the 1024-tile step.
const DIRECTIONAL_INTENSITY: f32 = 50.0;

#[derive(Clone, Copy)]
struct Shelf {
    x: u32,
    y: u32,
    height: u32,
}

struct Stamp {
    id: u64,
    face: u8,
    size: u32,
}

pub(super) fn pack_tiles(
    side: u32,
    sized: &[SizedRequest],
    max_tiles: u32,
) -> Result<Vec<(u64, u8, AtlasRect)>, u64> {
    let mut shelf = Shelf {
        x: 0,
        y: 0,
        height: 0,
    };
    let mut out = Vec::new();
    let mut used = 0u32;
    for light in sized {
        let count = u32::from(light.tiles);
        if used.saturating_add(count) > max_tiles {
            return Err(light.id);
        }
        let gaps = count.saturating_sub(1);
        let run = light
            .size
            .saturating_mul(count)
            .saturating_add(gaps.saturating_mul(ATLAS_GUTTER));
        if !try_place(&mut shelf, light, run, side, &mut out) {
            return Err(light.id);
        }
        used = used.saturating_add(count);
    }
    Ok(out)
}

/// Put every face of one light on the current row, opening a new row when
/// the run does not fit. `false` when the light does not fit at all.
fn try_place(
    shelf: &mut Shelf,
    light: &SizedRequest,
    run: u32,
    side: u32,
    out: &mut Vec<(u64, u8, AtlasRect)>,
) -> bool {
    if run > side {
        return false;
    }
    if shelf.x.saturating_add(run) > side {
        shelf.x = 0;
        shelf.y = shelf.y.saturating_add(shelf.height);
        shelf.height = 0;
    }
    if shelf.y.saturating_add(light.size) > side {
        return false;
    }
    let mut placed = Vec::with_capacity(light.tiles as usize);
    let mut cursor = *shelf;
    for face in 0..light.tiles {
        place_on_row(
            Stamp {
                id: light.id,
                face,
                size: light.size,
            },
            &mut cursor,
            &mut placed,
        );
    }
    *shelf = cursor;
    out.extend(placed);
    true
}

fn place_on_row(stamp: Stamp, shelf: &mut Shelf, placed: &mut Vec<(u64, u8, AtlasRect)>) {
    placed.push((
        stamp.id,
        stamp.face,
        AtlasRect {
            x: shelf.x,
            y: shelf.y,
            size: stamp.size,
        },
    ));
    shelf.x = shelf
        .x
        .saturating_add(stamp.size)
        .saturating_add(ATLAS_GUTTER);
    let pitch = stamp.size.saturating_add(ATLAS_GUTTER);
    shelf.height = shelf.height.max(pitch);
}

pub(super) fn finish(
    placed: Vec<(u64, u8, AtlasRect)>,
    sized: &[SizedRequest],
    memory: &AtlasMemory,
) -> Vec<AtlasTile> {
    placed
        .into_iter()
        .map(|(id, face, rect)| {
            let stamp = sized
                .iter()
                .find(|item| item.id == id)
                .map(|item| item.stamp)
                .unwrap_or(0);
            AtlasTile {
                id,
                face,
                rect,
                redraw: needs_redraw(memory, id, face, rect, stamp),
            }
        })
        .collect()
}

fn needs_redraw(memory: &AtlasMemory, id: u64, face: u8, rect: AtlasRect, stamp: u64) -> bool {
    if stamp == 0 {
        return true;
    }
    let Some(previous) = memory.previous.iter().find(|item| item.id == id) else {
        return true;
    };
    if previous.stamp != stamp {
        return true;
    }
    previous
        .rects
        .get(usize::from(face))
        .is_none_or(|old| *old != rect)
}

pub(super) fn remember(tiles: &[AtlasTile], sized: &[SizedRequest]) -> Vec<Remembered> {
    let mut out = Vec::new();
    for light in sized {
        let rects: Vec<AtlasRect> = tiles
            .iter()
            .filter(|tile| tile.id == light.id)
            .map(|tile| tile.rect)
            .collect();
        if rects.is_empty() {
            continue;
        }
        out.push(Remembered {
            id: light.id,
            size: light.size,
            stamp: light.stamp,
            rects,
        });
    }
    out
}

pub(super) fn stats_of(tiles: &[AtlasTile], dropped: u32, side: u32) -> AtlasStats {
    let mut lights = Vec::new();
    for tile in tiles {
        if !lights.contains(&tile.id) {
            lights.push(tile.id);
        }
    }
    AtlasStats {
        assigned_lights: lights.len() as u32,
        dropped_lights: dropped,
        tiles: tiles.len() as u32,
        used_texels: tiles
            .iter()
            .map(|tile| tile.rect.size * tile.rect.size)
            .sum(),
        capacity_texels: side.saturating_mul(side),
        redrawn: tiles.iter().filter(|tile| tile.redraw).count() as u32,
    }
}

/// Build one request per shadowed light the atlas owns and a shader can sample.
///
/// `window` is `(head, tail_slots)`: the uniform window, and how many
/// point/spot lights past it have a cluster record. `None` means clustering
/// is off and the tail is not sampled. A directional that owns the cascade stays
/// on the cascade. A directional without CSM, inside the window, is packed
/// here. Stamps stay zero: the cache is opt-in, and the caller writes the
/// view-projection hash when it is on.
pub(crate) fn requests_from_lights(
    lights: &[LightDesc],
    camera: [f32; 3],
    viewport_height: u32,
    csm_owner: Option<usize>,
    window: (usize, Option<usize>),
) -> Vec<AtlasRequest> {
    let (head, tail_slots) = window;
    let mut requests = Vec::new();
    let mut tail_used = 0usize;
    for (index, light) in lights.iter().enumerate() {
        let in_window = index < head;
        let in_tail = !in_window
            && tail_slots.is_some_and(|slots| {
                !matches!(light, LightDesc::Directional { .. }) && tail_used < slots
            });
        if in_tail {
            tail_used += 1;
        }
        if !in_window && !in_tail {
            continue;
        }
        if !light.shadow_cast().is_enabled() || csm_owner == Some(index) {
            continue;
        }
        let Some((kind, position, range)) = atlas_pose(light) else {
            continue;
        };
        let (mut screen_radius_px, mut distance_m) =
            project_influence(camera, position, range, viewport_height);
        let mut intensity = light_intensity(light);
        if kind == AtlasCaster::Directional {
            // The map covers the ortho box, not a sphere. 40 * 50 / 1 is
            // exactly the 1024-tile threshold, so a fresh directional lands
            // on the same side as the legacy shadow map.
            screen_radius_px = DIRECTIONAL_SCREEN_PX;
            distance_m = 1.0;
            intensity = DIRECTIONAL_INTENSITY;
        }
        requests.push(AtlasRequest {
            id: index as u64,
            kind,
            screen_radius_px,
            distance_m,
            intensity,
            hero: false,
            static_stamp: 0,
        });
    }
    requests
}

fn atlas_pose(light: &LightDesc) -> Option<(AtlasCaster, [f32; 3], f32)> {
    match light {
        LightDesc::Point {
            position, range, ..
        } => Some((AtlasCaster::Point, position.to_array(), range.get())),
        LightDesc::Spot {
            position, range, ..
        } => Some((AtlasCaster::Spot, position.to_array(), range.get())),
        LightDesc::Directional { .. } => Some((AtlasCaster::Directional, [0.0, 0.0, 0.0], 1.0)),
        // Shape shadows are not in this slice (#161); the request is
        // reported as dropped by the light upload.
        LightDesc::Rectangle { .. } | LightDesc::Disk { .. } => None,
    }
}

fn light_intensity(light: &LightDesc) -> f32 {
    match light {
        LightDesc::Point { intensity, .. }
        | LightDesc::Spot { intensity, .. }
        | LightDesc::Rectangle { intensity, .. }
        | LightDesc::Disk { intensity, .. } => *intensity,
        LightDesc::Directional { intensity, .. } => *intensity,
    }
}

fn project_influence(
    camera: [f32; 3],
    position: [f32; 3],
    range: f32,
    viewport_height: u32,
) -> (f32, f32) {
    let dx = position[0] - camera[0];
    let dy = position[1] - camera[1];
    let dz = position[2] - camera[2];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let radius =
        range.max(0.0) / distance.max(DISTANCE_FLOOR_M) * viewport_height as f32 * SCREEN_HALF;
    (radius, distance)
}

/// FNV-1a of every shadow view-projection, mixed with the caster stamp.
///
/// Hashing the matrix keeps the cache in step with range, cone angle,
/// direction and the camera fit. A zero hash becomes 1 so the caller can
/// still use 0 to mean "always redraw".
pub(crate) fn stamp_vps(vps: &[[[f32; 4]; 4]], caster: u64) -> u64 {
    let mut hash = FNV_OFFSET ^ caster;
    for vp in vps {
        for column in vp {
            for value in column {
                hash ^= u64::from(value.to_bits());
                hash = hash.wrapping_mul(FNV_PRIME);
            }
        }
    }
    if hash == 0 { 1 } else { hash }
}
