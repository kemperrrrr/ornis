//! Budgeted shadow atlas for point and spot lights (#161).
//!
//! One square depth texture holds every local shadow. A spot takes one
//! tile, a point takes six (one per cube face). Tile side is chosen from
//! importance — screen size of the influence, distance, intensity and a
//! hero flag — and kept across frames until the score leaves a band around
//! the size boundary, so a light sitting on the boundary does not flicker.
//! A tile whose light pose and caster stamp are unchanged is not redrawn.

use ornis_assets::scene::LightDesc;

use super::shadows::CUBE_FACE_COUNT;

/// Square tile sides the packer may assign, largest first.
pub const ATLAS_TILE_SIZES: [u32; 5] = [2048, 1024, 512, 256, 128];

/// Smallest tile. A light that cannot fit even this is dropped.
pub const ATLAS_MIN_TILE: u32 = 128;

/// Score multiplier for a hero light.
const HERO_WEIGHT: f32 = 4.0;

/// Distance floor so a light on the camera does not divide by zero.
const DISTANCE_FLOOR_M: f32 = 1.0;

/// Extra score required to step across a size boundary, as a fraction of
/// that boundary. Inside the band the previous size is kept.
const HYSTERESIS: f32 = 0.25;

/// How many tiles one caster occupies.
const SPOT_TILES: u8 = 1;
const POINT_TILES: u8 = CUBE_FACE_COUNT as u8;

/// What the atlas is packing a tile for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtlasCaster {
    /// One perspective tile down the spot axis.
    Spot,
    /// Six tiles, face order matching [`super::shadows::point_cube_face_vp`].
    Point,
}

/// One shadowed local light asking for atlas space.
#[derive(Clone, Copy, Debug)]
pub struct AtlasRequest {
    /// Stable identity. Hysteresis and the static cache key on it.
    pub id: u64,
    /// Spot or point.
    pub kind: AtlasCaster,
    /// Projected radius of the influence, in pixels.
    pub screen_radius_px: f32,
    /// Distance from the camera to the light, in meters.
    pub distance_m: f32,
    /// Radiometric intensity. Zero never raises the tile size.
    pub intensity: f32,
    /// Keeps a larger tile: the score is multiplied by [`HERO_WEIGHT`].
    pub hero: bool,
    /// Light pose mixed with the casters in its volume.
    ///
    /// `0` always redraws. Any other stamp redraws only when it differs
    /// from the stamp stored for this id.
    pub static_stamp: u64,
}

/// A square already placed in the atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasRect {
    /// Left edge, in texels.
    pub x: u32,
    /// Top edge, in texels.
    pub y: u32,
    /// Side length, in texels.
    pub size: u32,
}

/// One tile of one light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasTile {
    /// [`AtlasRequest::id`] this tile belongs to.
    pub id: u64,
    /// `0` for a spot. `0..6` for a point, in cube-face order.
    pub face: u8,
    /// Where the tile sits.
    pub rect: AtlasRect,
    /// `false` when the static cache says the previous contents are still valid.
    pub redraw: bool,
}

/// How full the atlas got on the last plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtlasStats {
    /// Lights that received every tile they need.
    pub assigned_lights: u32,
    /// Lights that asked and did not fit, even at [`ATLAS_MIN_TILE`].
    pub dropped_lights: u32,
    /// Tiles placed.
    pub tiles: u32,
    /// Texels covered by placed tiles (gaps in the shelf are not counted).
    pub used_texels: u32,
    /// `side * side` of the atlas this plan targeted.
    pub capacity_texels: u32,
    /// Tiles whose depth must be rendered again.
    pub redrawn: u32,
}

/// Previous sizes and stamps. Kept by the caller across frames.
#[derive(Clone, Debug, Default)]
pub struct AtlasMemory {
    previous: Vec<Remembered>,
}

#[derive(Clone, Debug)]
struct Remembered {
    id: u64,
    size: u32,
    stamp: u64,
    rects: Vec<AtlasRect>,
}

#[derive(Clone, Copy)]
struct SizedRequest {
    id: u64,
    tiles: u8,
    size: u32,
    stamp: u64,
}

/// Place `requests` into a square atlas of side `side`.
///
/// The same requests, memory and side always produce the same tiles.
/// `memory` is updated to this frame's placement so the next call can
/// hold sizes and skip static redraws.
pub fn plan_atlas(
    requests: &[AtlasRequest],
    side: u32,
    memory: &mut AtlasMemory,
) -> (Vec<AtlasTile>, AtlasStats) {
    let mut sized: Vec<SizedRequest> = requests
        .iter()
        .map(|request| SizedRequest {
            id: request.id,
            tiles: tile_count(request.kind),
            size: size_with_hysteresis(importance(request), request.id, memory),
            stamp: request.static_stamp,
        })
        .collect();
    let mut dropped = 0u32;
    let placed = loop {
        sized.sort_by(|a, b| b.size.cmp(&a.size).then(a.id.cmp(&b.id)));
        match pack(side, &sized) {
            Ok(tiles) => break tiles,
            Err(id) => {
                if !shrink(&mut sized, id) {
                    sized.retain(|item| item.id != id);
                    dropped += 1;
                }
            }
        }
    };
    let tiles = finish(placed, &sized, memory);
    let stats = stats_of(&tiles, dropped, side);
    memory.previous = remember(&tiles, &sized);
    (tiles, stats)
}

/// Importance used to pick a tile side. Higher covers more of the screen,
/// is closer, is brighter, or is marked hero.
pub fn importance(request: &AtlasRequest) -> f32 {
    let screen = request.screen_radius_px.max(0.0);
    let distance = request.distance_m.max(DISTANCE_FLOOR_M);
    let hero = if request.hero { HERO_WEIGHT } else { 1.0 };
    screen * request.intensity.max(0.0) * hero / distance
}

fn tile_count(kind: AtlasCaster) -> u8 {
    match kind {
        AtlasCaster::Spot => SPOT_TILES,
        AtlasCaster::Point => POINT_TILES,
    }
}

fn size_with_hysteresis(score: f32, id: u64, memory: &AtlasMemory) -> u32 {
    let fresh = size_for_score(score);
    let Some(previous) = memory.previous.iter().find(|item| item.id == id) else {
        return fresh;
    };
    if fresh == previous.size {
        return previous.size;
    }
    let boundary = boundary_between(previous.size, fresh);
    let margin = boundary * HYSTERESIS;
    let keep = if fresh > previous.size {
        score < boundary + margin
    } else {
        score > boundary - margin
    };
    if keep { previous.size } else { fresh }
}

fn size_for_score(score: f32) -> u32 {
    ATLAS_TILE_SIZES
        .into_iter()
        .find(|size| score >= size_threshold(*size))
        .unwrap_or(ATLAS_MIN_TILE)
}

/// Score at which `size` becomes available. The minimum tile has no floor.
fn size_threshold(size: u32) -> f32 {
    match size {
        2048 => 8_000.0,
        1024 => 2_000.0,
        512 => 500.0,
        256 => 120.0,
        _ => 0.0,
    }
}

fn boundary_between(from: u32, to: u32) -> f32 {
    size_threshold(from.max(to))
}

/// Shrink `id` by one tile step. `false` when it is already at the minimum
/// (the caller drops it).
fn shrink(sized: &mut [SizedRequest], id: u64) -> bool {
    let Some(item) = sized.iter_mut().find(|item| item.id == id) else {
        return false;
    };
    let Some(next) = ATLAS_TILE_SIZES
        .iter()
        .copied()
        .find(|size| *size < item.size)
    else {
        return false;
    };
    item.size = next;
    true
}

struct Shelf {
    x: u32,
    y: u32,
    height: u32,
}

fn pack(side: u32, sized: &[SizedRequest]) -> Result<Vec<(u64, u8, AtlasRect)>, u64> {
    let mut shelf = Shelf {
        x: 0,
        y: 0,
        height: 0,
    };
    let mut out = Vec::new();
    for light in sized {
        let mut placed = Vec::with_capacity(light.tiles as usize);
        let mut cursor = shelf;
        for face in 0..light.tiles {
            if !place_one(side, light.size, &mut cursor, &mut placed, light.id, face) {
                return Err(light.id);
            }
        }
        shelf = cursor;
        out.extend(placed);
    }
    Ok(out)
}

fn place_one(
    side: u32,
    size: u32,
    shelf: &mut Shelf,
    placed: &mut Vec<(u64, u8, AtlasRect)>,
    id: u64,
    face: u8,
) -> bool {
    if size > side {
        return false;
    }
    if shelf.x + size > side {
        shelf.x = 0;
        shelf.y += shelf.height;
        shelf.height = 0;
    }
    if shelf.y + size > side {
        return false;
    }
    placed.push((
        id,
        face,
        AtlasRect {
            x: shelf.x,
            y: shelf.y,
            size,
        },
    ));
    shelf.x += size;
    shelf.height = shelf.height.max(size);
    true
}

fn finish(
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
            let redraw = needs_redraw(memory, id, face, rect, stamp);
            AtlasTile {
                id,
                face,
                rect,
                redraw,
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
        .get(face as usize)
        .is_none_or(|old| *old != rect)
}

fn remember(tiles: &[AtlasTile], sized: &[SizedRequest]) -> Vec<Remembered> {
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

/// Build one request per shadowed point or spot. Directional lights stay
/// on the cascade or the legacy layer array.
pub(super) fn requests_from_lights(
    lights: &[LightDesc],
    camera: [f32; 3],
    viewport_height: u32,
    caster_stamp: u64,
) -> Vec<AtlasRequest> {
    let mut requests = Vec::new();
    for (index, light) in lights.iter().enumerate() {
        if !light.shadow_cast().is_enabled() {
            continue;
        }
        let Some((kind, position, range, pose)) = atlas_pose(light) else {
            continue;
        };
        let (screen_radius_px, distance_m) =
            project_influence(camera, position, range, viewport_height);
        requests.push(AtlasRequest {
            id: index as u64,
            kind,
            screen_radius_px,
            distance_m,
            intensity: light_intensity(light),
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
        LightDesc::Directional { .. } => None,
    }
}

fn light_intensity(light: &LightDesc) -> f32 {
    match light {
        LightDesc::Point { intensity, .. } | LightDesc::Spot { intensity, .. } => *intensity,
        LightDesc::Directional { .. } => 0.0,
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
    let radius = range.max(0.0) / distance.max(DISTANCE_FLOOR_M) * viewport_height as f32 * 0.5;
    (radius, distance)
}

fn pose_stamp(pose: &[f32; 6], caster_stamp: u64) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for value in pose {
        hash ^= u64::from(value.to_bits());
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^= caster_stamp;
    if hash == 0 { 1 } else { hash }
}

fn stats_of(tiles: &[AtlasTile], dropped: u32, side: u32) -> AtlasStats {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(id: u64, screen: f32, distance: f32, intensity: f32) -> AtlasRequest {
        AtlasRequest {
            id,
            kind: AtlasCaster::Spot,
            screen_radius_px: screen,
            distance_m: distance,
            intensity,
            hero: false,
            static_stamp: 0,
        }
    }

    #[test]
    fn the_same_requests_pack_the_same_way() {
        let requests = [spot(2, 40.0, 10.0, 10.0), spot(1, 400.0, 4.0, 100.0)];
        let mut a = AtlasMemory::default();
        let mut b = AtlasMemory::default();
        let (left, _) = plan_atlas(&requests, 2048, &mut a);
        let (right, _) = plan_atlas(&requests, 2048, &mut b);
        assert_eq!(left, right);
    }

    #[test]
    fn input_order_does_not_change_placement() {
        let mut memory = AtlasMemory::default();
        let forward = [spot(1, 80.0, 8.0, 20.0), spot(2, 80.0, 8.0, 20.0)];
        let (first, _) = plan_atlas(&forward, 1024, &mut memory);
        let mut memory = AtlasMemory::default();
        let backward = [spot(2, 80.0, 8.0, 20.0), spot(1, 80.0, 8.0, 20.0)];
        let (second, _) = plan_atlas(&backward, 1024, &mut memory);
        assert_eq!(first, second);
    }

    #[test]
    fn a_larger_screen_footprint_gets_a_larger_tile() {
        let mut memory = AtlasMemory::default();
        let (tiles, _) = plan_atlas(
            &[spot(1, 10.0, 40.0, 1.0), spot(2, 800.0, 2.0, 200.0)],
            4096,
            &mut memory,
        );
        let small = tiles.iter().find(|tile| tile.id == 1).unwrap();
        let large = tiles.iter().find(|tile| tile.id == 2).unwrap();
        assert!(large.rect.size > small.rect.size);
    }

    #[test]
    fn a_hero_outranks_an_equal_light() {
        let mut plain = spot(1, 40.0, 10.0, 10.0);
        let mut hero = spot(2, 40.0, 10.0, 10.0);
        hero.hero = true;
        plain.hero = false;
        let mut memory = AtlasMemory::default();
        let (tiles, _) = plan_atlas(&[plain, hero], 4096, &mut memory);
        let plain_size = tiles.iter().find(|tile| tile.id == 1).unwrap().rect.size;
        let hero_size = tiles.iter().find(|tile| tile.id == 2).unwrap().rect.size;
        assert!(hero_size > plain_size);
    }

    #[test]
    fn thirty_two_equal_spots_fit_in_a_2048_atlas() {
        let requests: Vec<AtlasRequest> = (0..32).map(|id| spot(id, 30.0, 12.0, 8.0)).collect();
        let mut memory = AtlasMemory::default();
        let (tiles, stats) = plan_atlas(&requests, 2048, &mut memory);
        assert_eq!(stats.dropped_lights, 0);
        assert_eq!(stats.assigned_lights, 32);
        assert_eq!(tiles.len(), 32);
        assert!(stats.used_texels <= stats.capacity_texels);
    }

    #[test]
    fn a_point_light_takes_six_faces_in_order() {
        let mut memory = AtlasMemory::default();
        let request = AtlasRequest {
            kind: AtlasCaster::Point,
            ..spot(7, 40.0, 8.0, 20.0)
        };
        let (tiles, stats) = plan_atlas(&[request], 2048, &mut memory);
        assert_eq!(stats.dropped_lights, 0);
        assert_eq!(tiles.len(), CUBE_FACE_COUNT);
        let faces: Vec<u8> = tiles.iter().map(|tile| tile.face).collect();
        assert_eq!(faces, (0..CUBE_FACE_COUNT as u8).collect::<Vec<_>>());
        let vps: Vec<_> = (0..CUBE_FACE_COUNT)
            .map(|face| super::super::shadows::point_cube_face_vp([1.0, 2.0, 3.0], 10.0, face))
            .collect();
        assert!(vps.windows(2).all(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn a_light_on_the_size_boundary_keeps_its_tile() {
        let mut memory = AtlasMemory::default();
        // Score 480 sits in the 256 tile (the 512 tile opens at 500).
        let first = spot(1, 480.0, 1.0, 1.0);
        let (tiles, _) = plan_atlas(&[first], 4096, &mut memory);
        let held = tiles[0].rect.size;
        assert_eq!(held, 256);
        // Just across the boundary, still inside the hysteresis band.
        let (again, _) = plan_atlas(&[spot(1, 520.0, 1.0, 1.0)], 4096, &mut memory);
        assert_eq!(again[0].rect.size, held);
        let (grown, _) = plan_atlas(&[spot(1, 3_000.0, 1.0, 1.0)], 4096, &mut memory);
        assert!(grown[0].rect.size > held);
    }

    #[test]
    fn an_unchanged_stamp_is_not_redrawn() {
        let mut request = spot(1, 40.0, 10.0, 10.0);
        request.static_stamp = 9;
        let mut memory = AtlasMemory::default();
        let (first, stats) = plan_atlas(&[request], 1024, &mut memory);
        assert!(first[0].redraw);
        assert_eq!(stats.redrawn, 1);
        let (second, stats) = plan_atlas(&[request], 1024, &mut memory);
        assert!(!second[0].redraw);
        assert_eq!(stats.redrawn, 0);
        request.static_stamp = 10;
        let (third, _) = plan_atlas(&[request], 1024, &mut memory);
        assert!(third[0].redraw);
    }

    #[test]
    fn a_zero_stamp_always_redraws() {
        let request = spot(1, 40.0, 10.0, 10.0);
        let mut memory = AtlasMemory::default();
        let _ = plan_atlas(&[request], 1024, &mut memory);
        let (second, _) = plan_atlas(&[request], 1024, &mut memory);
        assert!(second[0].redraw);
    }

    #[test]
    fn a_light_that_does_not_fit_is_dropped() {
        let mut memory = AtlasMemory::default();
        let (tiles, stats) = plan_atlas(
            &[spot(1, 40.0, 8.0, 10.0), spot(2, 40.0, 8.0, 10.0)],
            ATLAS_MIN_TILE,
            &mut memory,
        );
        assert_eq!(tiles.len(), 1);
        assert_eq!(stats.assigned_lights, 1);
        assert_eq!(stats.dropped_lights, 1);
    }
}
