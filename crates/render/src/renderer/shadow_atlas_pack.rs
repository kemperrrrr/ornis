//! Shelf packing and light-request construction for the shadow atlas.
//!
//! Kept beside [`super`] so the planner file stays inside the module-length
//! cap. The shelf walks left to right and opens a new row when the next
//! tile does not fit.

use ornis_assets::scene::LightDesc;

use super::{
    AtlasCaster, AtlasMemory, AtlasRect, AtlasRequest, AtlasStats, AtlasTile, DISTANCE_FLOOR_M,
    Remembered, SizedRequest,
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
) -> Result<Vec<(u64, u8, AtlasRect)>, u64> {
    let mut shelf = Shelf {
        x: 0,
        y: 0,
        height: 0,
    };
    let mut out = Vec::new();
    for light in sized {
        let run = light.size.saturating_mul(u32::from(light.tiles));
        if run > side {
            return Err(light.id);
        }
        if shelf.x + run > side {
            shelf.x = 0;
            shelf.y = shelf.y.saturating_add(shelf.height);
            shelf.height = 0;
        }
        if shelf.y.saturating_add(light.size) > side {
            return Err(light.id);
        }
        let mut placed = Vec::with_capacity(light.tiles as usize);
        let mut cursor = shelf;
        for face in 0..light.tiles {
            let stamp = Stamp {
                id: light.id,
                face,
                size: light.size,
            };
            place_on_row(stamp, &mut cursor, &mut placed);
        }
        shelf = cursor;
        out.extend(placed);
    }
    Ok(out)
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
    shelf.x += stamp.size;
    shelf.height = shelf.height.max(stamp.size);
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

/// Build one request per shadowed point or spot. Directional lights stay
/// on the cascade or the legacy layer array.
pub(crate) fn requests_from_lights(
    lights: &[LightDesc],
    camera: [f32; 3],
    viewport_height: u32,
    caster_stamp: u64,
    csm_owner: Option<usize>,
) -> Vec<AtlasRequest> {
    let mut requests = Vec::new();
    for (index, light) in lights.iter().enumerate() {
        if !light.shadow_cast().is_enabled() || csm_owner == Some(index) {
            continue;
        }
        let Some((kind, position, range, pose)) = atlas_pose(light) else {
            continue;
        };
        let (mut screen_radius_px, mut distance_m) =
            project_influence(camera, position, range, viewport_height);
        let mut intensity = light_intensity(light);
        if kind == AtlasCaster::Directional {
            // A directional map covers the ortho box, not a sphere around
            // the camera, so the score is fixed at the 1024-tile step.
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
            static_stamp: pose_stamp(&pose, caster_stamp),
        });
    }
    requests
}

fn atlas_pose(light: &LightDesc) -> Option<(AtlasCaster, [f32; 3], f32, [f32; 6])> {
    match light {
        LightDesc::Point {
            position, range, ..
        } => {
            let position = position.to_array();
            Some((
                AtlasCaster::Point,
                position,
                range.get(),
                [position[0], position[1], position[2], 0.0, 0.0, 0.0],
            ))
        }
        LightDesc::Spot {
            position,
            direction,
            range,
            ..
        } => {
            let position = position.to_array();
            let axis = direction.as_array();
            Some((
                AtlasCaster::Spot,
                position,
                range.get(),
                [
                    position[0],
                    position[1],
                    position[2],
                    axis[0],
                    axis[1],
                    axis[2],
                ],
            ))
        }
        LightDesc::Directional { .. } => Some((
            AtlasCaster::Directional,
            [0.0, 0.0, 0.0],
            1.0,
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        )),
    }
}

fn light_intensity(light: &LightDesc) -> f32 {
    match light {
        LightDesc::Point { intensity, .. } | LightDesc::Spot { intensity, .. } => *intensity,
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

fn pose_stamp(pose: &[f32; 6], caster_stamp: u64) -> u64 {
    let mut hash = FNV_OFFSET;
    for value in pose {
        hash ^= u64::from(value.to_bits());
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash ^= caster_stamp;
    if hash == 0 { 1 } else { hash }
}
