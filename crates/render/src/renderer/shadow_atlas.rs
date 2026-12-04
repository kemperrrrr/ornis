//! Budgeted shadow atlas for point and spot lights (#161).
//!
//! One square depth texture holds every local shadow. A spot takes one
//! tile, a point takes six (one per cube face). Tile side is chosen from
//! importance — screen size of the influence, distance, intensity and a
//! hero flag — and kept across frames until the score leaves a band around
//! the size boundary, so a light sitting on the boundary does not flicker.
//! A tile is redrawn every frame unless the caller opts into the static
//! cache and supplies a non-zero caster stamp. With both, a tile whose
//! shadow matrix and caster stamp are unchanged is left as it was.
//! Point faces share a row but are not neighbours on the cube, so the
//! atlas sample is not continuous across a cube edge (#161): the seam is
//! about one texel, where the legacy cube sampler would filter across.

use super::shadows::CUBE_FACE_COUNT;

/// Square tile sides the packer may assign, largest first.
pub const ATLAS_TILE_SIZES: [u32; 5] = [2048, 1024, 512, 256, 128];

/// Smallest tile. A light that cannot fit even this is dropped.
pub const ATLAS_MIN_TILE: u32 = 128;

/// Texels left empty between tiles, including the six faces of one point.
///
/// The comparison sampler's 2×2 footprint must not read the next tile.
/// Faces of one point sit in one row but are not neighbours on the cube
/// (`+X` is stored beside `−X`).
pub const ATLAS_GUTTER: u32 = 2;

/// Largest atlas side. Devices that allow more stay at this cap.
pub const ATLAS_MAX_SIDE: u32 = 4096;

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
    /// One ortho tile for a non-cascaded directional light.
    Directional,
    /// Six tiles, face order matching [`super::shadows::point_cube_face_vp`].
    Point,
}

/// One shadowed local light asking for atlas space.
#[derive(Clone, Copy, Debug)]
pub struct AtlasRequest {
    /// Light index in the upload slice.
    ///
    /// Inserting a light at the front of the slice shifts every later id,
    /// and the hysteresis memory moves with it. `LightDesc` has no stabler key.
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
    /// View-projection hash mixed with the caster stamp.
    ///
    /// `0` always redraws. Any other stamp redraws only when it differs
    /// from the stamp stored for this id.
    pub static_stamp: u64,
}

/// One depth draw into the atlas.
#[derive(Clone, Copy, Debug)]
pub(super) struct AtlasGpuDraw {
    /// Index into the scene light slice.
    pub id: u64,
    /// Light-space clip matrix for this tile.
    pub vp: [[f32; 4]; 4],
    /// Pixel rect in the atlas.
    pub rect: AtlasRect,
    /// Cube faces flip winding; spots and directionals do not.
    pub mirrored: bool,
    /// `false` when the previous depth in this rect is still valid.
    pub redraw: bool,
}

/// How many atlas draws the renderer keeps VP buffers for.
pub(super) const MAX_ATLAS_DRAWS: usize = 128;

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
    importance: f32,
}

/// Place `requests` into a square atlas of side `side`.
///
/// The same requests, memory and side always produce the same tiles.
/// `memory` is updated to this frame's placement so the next call can
/// hold sizes and skip static redraws.
#[cfg(test)]
pub fn plan_atlas(
    requests: &[AtlasRequest],
    side: u32,
    memory: &mut AtlasMemory,
) -> (Vec<AtlasTile>, AtlasStats) {
    plan_atlas_limited(requests, side, memory, u32::MAX)
}

/// [`plan_atlas`] that also refuses a light whose tiles would not all fit
/// in `max_tiles`. A point is six draws: it is packed whole or dropped.
pub(super) fn plan_atlas_limited(
    requests: &[AtlasRequest],
    side: u32,
    memory: &mut AtlasMemory,
    max_tiles: u32,
) -> (Vec<AtlasTile>, AtlasStats) {
    let mut sized: Vec<SizedRequest> = requests
        .iter()
        .map(|request| SizedRequest {
            id: request.id,
            tiles: tile_count(request.kind),
            size: size_with_hysteresis(importance(request), request.id, memory),
            stamp: request.static_stamp,
            importance: importance(request),
        })
        .collect();
    let mut dropped = 0u32;
    let placed = loop {
        sized.sort_by(|a, b| {
            b.size
                .cmp(&a.size)
                .then_with(|| b.importance.total_cmp(&a.importance))
                .then(a.id.cmp(&b.id))
        });
        match pack(side, &sized, max_tiles) {
            Ok(tiles) => break tiles,
            Err(id) => {
                if !shrink(&mut sized, id) {
                    sized.retain(|item| item.id != id);
                    dropped += 1;
                }
            }
        }
    };
    let tiles = pack::finish(placed, &sized, memory);
    let stats = pack::stats_of(&tiles, dropped, side);
    memory.previous = pack::remember(&tiles, &sized);
    (tiles, stats)
}

/// Importance used to pick a tile side. Higher covers more of the screen,
/// is closer, is brighter, or is marked hero.
///
/// `screen_radius_px` is already proportional to range over distance, and
/// the score divides by distance again, so a nearer light wins by about
/// `1/d²`. A light on the camera outranks a far one of the same intensity.
pub fn importance(request: &AtlasRequest) -> f32 {
    let screen = request.screen_radius_px.max(0.0);
    let distance = request.distance_m.max(DISTANCE_FLOOR_M);
    let hero = if request.hero { HERO_WEIGHT } else { 1.0 };
    screen * request.intensity.max(0.0) * hero / distance
}

fn tile_count(kind: AtlasCaster) -> u8 {
    match kind {
        AtlasCaster::Spot | AtlasCaster::Directional => SPOT_TILES,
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
    if fresh > previous.size {
        grown_size(score, previous.size, fresh)
    } else {
        shrunk_size(score, previous.size, fresh)
    }
}

/// Largest size in `(previous, fresh]` whose threshold is cleared with the
/// hysteresis margin. A jump from 256 to a 1024-score therefore lands on
/// 512 when 1024's own margin is not yet cleared, instead of sticking at 256.
fn grown_size(score: f32, previous: u32, fresh: u32) -> u32 {
    let mut chosen = previous;
    for size in ATLAS_TILE_SIZES {
        if size <= previous || size > fresh {
            continue;
        }
        let boundary = size_threshold(size);
        let margin = boundary * HYSTERESIS;
        if score >= boundary + margin && size > chosen {
            chosen = size;
        }
    }
    chosen
}

/// Keep `previous` until the score falls out of its own margin, then take
/// the size the score selects.
fn shrunk_size(score: f32, previous: u32, fresh: u32) -> u32 {
    let boundary = size_threshold(previous);
    let margin = boundary * HYSTERESIS;
    if score > boundary - margin {
        previous
    } else {
        fresh
    }
}

fn size_for_score(score: f32) -> u32 {
    ATLAS_TILE_SIZES
        .into_iter()
        .find(|size| score >= size_threshold(*size))
        .unwrap_or(ATLAS_MIN_TILE)
}

/// Score at which a 2048 tile becomes available.
const SCORE_2048: f32 = 8_000.0;
/// Score at which a 1024 tile becomes available.
const SCORE_1024: f32 = 2_000.0;
/// Score at which a 512 tile becomes available.
const SCORE_512: f32 = 500.0;
/// Score at which a 256 tile becomes available.
const SCORE_256: f32 = 120.0;

/// Score at which `size` becomes available. The minimum tile has no floor.
fn size_threshold(size: u32) -> f32 {
    match size {
        2048 => SCORE_2048,
        1024 => SCORE_1024,
        512 => SCORE_512,
        256 => SCORE_256,
        _ => 0.0,
    }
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

#[path = "shadow_atlas_pack.rs"]
mod pack;

fn pack(
    side: u32,
    sized: &[SizedRequest],
    max_tiles: u32,
) -> Result<Vec<(u64, u8, AtlasRect)>, u64> {
    pack::pack_tiles(side, sized, max_tiles)
}

pub(super) use pack::{requests_from_lights, stamp_vps};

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
        assert_eq!(
            tiles[1].rect.x,
            tiles[0].rect.x + tiles[0].rect.size + ATLAS_GUTTER
        );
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
    fn a_jump_across_several_sizes_clears_each_boundary() {
        let mut memory = AtlasMemory::default();
        let (first, _) = plan_atlas(&[spot(1, 200.0, 1.0, 1.0)], 4096, &mut memory);
        assert_eq!(first[0].rect.size, 256);
        // 2400 clears the 512 margin (625) and not the 1024 margin (2500).
        let (mid, _) = plan_atlas(&[spot(1, 2_400.0, 1.0, 1.0)], 4096, &mut memory);
        assert_eq!(mid[0].rect.size, 512);
        let mut memory = AtlasMemory::default();
        let (small, _) = plan_atlas(&[spot(3, 80.0, 1.0, 1.0)], 4096, &mut memory);
        assert_eq!(small[0].rect.size, 128);
        // 9000 clears 1024's margin and not 2048's (10000).
        let (jumped, _) = plan_atlas(&[spot(3, 9_000.0, 1.0, 1.0)], 4096, &mut memory);
        assert_eq!(jumped[0].rect.size, 1024);
    }

    #[test]
    fn a_point_past_the_draw_budget_is_dropped_whole() {
        let mut memory = AtlasMemory::default();
        let point = AtlasRequest {
            kind: AtlasCaster::Point,
            ..spot(1, 40.0, 8.0, 20.0)
        };
        let (tiles, stats) =
            plan_atlas_limited(&[point, spot(2, 40.0, 8.0, 20.0)], 4096, &mut memory, 4);
        assert!(tiles.iter().all(|tile| tile.id != 1));
        assert!(tiles.iter().any(|tile| tile.id == 2));
        assert_eq!(stats.dropped_lights, 1);
        assert_eq!(stats.assigned_lights, 1);
    }

    #[test]
    fn equal_tiles_keep_the_more_important_light() {
        let mut memory = AtlasMemory::default();
        let dim = spot(1, 30.0, 12.0, 1.0);
        let bright = spot(2, 30.0, 12.0, 8.0);
        let (tiles, _) = plan_atlas(&[dim, bright], ATLAS_MIN_TILE, &mut memory);
        assert_eq!(tiles.len(), 1);
        assert_eq!(tiles[0].id, 2);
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

    #[test]
    fn gutters_match() {
        let mut memory = AtlasMemory::default();
        let _ = plan_atlas(&[], ATLAS_MIN_TILE, &mut memory);
        assert_eq!(ATLAS_GUTTER as f32, ornis_gpu_pbr::ATLAS_GUTTER_TEXELS);
    }

    #[test]
    fn a_light_outside_the_sampled_window_is_not_requested() {
        use ornis_assets::scene::{LightDesc, ShadowCast};
        use ornis_core::units::{Degrees, Meters, UnitVec3};
        /// Uniform window the renderer publishes.
        const WINDOW: usize = 8;
        /// Spots past that window in this fixture.
        const TAIL: usize = 2;
        let spot = LightDesc::Spot {
            position: glam::Vec3::new(0.0, 4.0, 0.0),
            direction: UnitVec3::normalize(glam::Vec3::new(0.0, -1.0, 0.0)).expect("axis"),
            intensity: 10.0,
            color: [1.0, 1.0, 1.0],
            range: Meters::new(20.0),
            inner_angle: Degrees::new(20.0),
            outer_angle: Degrees::new(30.0),
            shadow: ShadowCast::Enabled,
        };
        let lights = vec![spot; WINDOW + TAIL];
        let camera = [0.0, 0.0, 0.0];
        /// Viewport height used only to build a screen radius.
        const VIEW_PX: u32 = 720;
        let closed = super::requests_from_lights(&lights, camera, VIEW_PX, None, (WINDOW, None));
        assert_eq!(closed.len(), WINDOW);
        assert!(closed.iter().all(|request| request.id < WINDOW as u64));
        let one = super::requests_from_lights(&lights, camera, VIEW_PX, None, (WINDOW, Some(1)));
        assert!(one.iter().any(|request| request.id == WINDOW as u64));
        assert!(one.iter().all(|request| request.id <= WINDOW as u64));
    }
}
