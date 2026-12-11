//! Mesh LOD selection of the camera view (#126).
//!
//! A shared-batch mesh may carry coarser levels next to its full geometry
//! ([`Mesh::lods`](crate::Mesh::lods), e.g.
//! [`create_sphere_lods`](crate::mesh::create_sphere_lods)). [`LodSelection`]
//! holds the projected sizes at which an instance moves to the next coarser
//! level, and [`LodView::of`] resolves them against the view-projection the
//! camera pass rasterizes with. The CPU frame culler orders the camera list
//! by level and the g-buffer and forward passes draw one range per level.
//! The shadow views draw each caster with the level [`ShadowLod`] derives
//! from the camera's (#373): by default the camera's own, so a surface the
//! camera sees and the depth it is shadow-tested against come from the
//! same triangles.
//!
//! The projected size is the one of the screen-size test of
//! [`DetailCulling`](crate::DetailCulling): a sphere of radius `r` at eye
//! distance `d` covers about `k · r / d` of the viewport height, with `k`
//! the vertical projection scale. Each boundary `L` therefore becomes an eye
//! distance per unit of radius, `scale_L = k / screen_sizes[L]`, and the
//! level of an instance is the number of boundaries its sphere lies beyond
//! (`d² > (scale_L · r)²`).
//!
//! Hysteresis keeps an instance near a boundary from switching every frame:
//! an instance that drew with a level finer than the boundary leaves only
//! beyond `scale_L · (1 + h)`, one that drew coarser comes back only within
//! `scale_L · (1 − h)`. The selection accepts only boundaries whose bands do
//! not overlap ([`LodSelection::boundaries`]), so the level is the count of
//! passed boundaries and re-evaluating it with its own result as the
//! previous level returns the same level.
//!
//! Like detail culling, LOD changes pixels, so it is off by default
//! ([`LodSelection::OFF`]).

use glam::{Mat4, Vec3};

use crate::detail_cull::{perspective, size_scale};

/// Most levels a shared-batch draw splits into: the full mesh (level 0) and
/// three coarser ones.
pub const MAX_LOD_LEVELS: usize = 4;

/// Boundaries between [`MAX_LOD_LEVELS`] levels.
pub const LOD_BOUNDARIES: usize = MAX_LOD_LEVELS - 1;

/// Hysteresis of a selection spelled through [`LodSelection::from_spec`].
pub const DEFAULT_LOD_HYSTERESIS: f32 = 0.1;

/// Largest accepted hysteresis: wider bands would leave no room between
/// boundaries of practical size ratios.
const MAX_HYSTERESIS: f32 = 0.5;

/// Projected sizes at which instances of the camera view switch to coarser
/// mesh levels (#126); see the module docs. [`Self::OFF`] (the default)
/// draws every instance with level 0.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LodSelection {
    /// Projected diameters, as a share of the viewport height (like
    /// [`DetailCulling::min_screen_size`](crate::DetailCulling::min_screen_size)),
    /// below which an instance draws with the next coarser level:
    /// `screen_sizes[0]` separates levels 0 and 1, and so on. The sizes
    /// must descend; the first zero, non-finite, or out-of-order size ends
    /// the list ([`Self::boundaries`]).
    pub screen_sizes: [f32; LOD_BOUNDARIES],
    /// Relative width of the band around each boundary in which an instance
    /// keeps the side it drew with in the previous frame (`0.1`: ±10 % of
    /// the boundary distance). Clamped to `0..=0.5`; a non-finite value
    /// means none.
    pub hysteresis: f32,
}

impl LodSelection {
    /// No boundary: every instance draws with level 0.
    pub const OFF: Self = Self {
        screen_sizes: [0.0; LOD_BOUNDARIES],
        hysteresis: 0.0,
    };

    /// Whether no boundary is usable.
    #[must_use]
    pub fn is_off(self) -> bool {
        self.boundaries().1 == 0
    }

    /// [`Self::hysteresis`] clamped to `0..=0.5`, `0` when not finite.
    #[must_use]
    pub fn band(self) -> f32 {
        match self.hysteresis.is_finite() {
            true => self.hysteresis.clamp(0.0, MAX_HYSTERESIS),
            false => 0.0,
        }
    }

    /// The usable boundaries: the leading sizes that are finite and
    /// positive and descend steeply enough that the hysteresis bands of
    /// neighbours stay apart (`next < size · (1 − h) / (1 + h)`). Returns
    /// the sizes and how many of them are usable.
    #[must_use]
    pub fn boundaries(self) -> ([f32; LOD_BOUNDARIES], usize) {
        let band = self.band();
        let ratio = (1.0 - band) / (1.0 + band);
        let mut count = 0;
        let mut previous = f32::INFINITY;
        for &size in &self.screen_sizes {
            let usable = size.is_finite() && size > 0.0 && size < previous * ratio;
            if !usable {
                break;
            }
            previous = size;
            count += 1;
        }
        (self.screen_sizes, count)
    }

    /// The selection spelled `spec`, as hosts read it from a CLI flag or an
    /// environment variable: `off`, or up to three comma-separated sizes
    /// (`0.1,0.04,0.015`) with [`DEFAULT_LOD_HYSTERESIS`]. `None` for any
    /// other spelling.
    #[must_use]
    pub fn from_spec(spec: &str) -> Option<Self> {
        let spec = spec.trim();
        if spec.eq_ignore_ascii_case("off") {
            return Some(Self::OFF);
        }
        let mut screen_sizes = [0.0; LOD_BOUNDARIES];
        let mut parts = spec.split(',');
        for slot in &mut screen_sizes {
            match parts.next() {
                Some(part) => *slot = part.trim().parse().ok()?,
                None => break,
            }
        }
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            screen_sizes,
            hysteresis: DEFAULT_LOD_HYSTERESIS,
        })
    }
}

/// Level the shadow views draw each caster with (#373), given the level the
/// camera selection gives it ([`Renderer3D::set_shadow_lod`]).
///
/// The camera level is the one of [`LodView::level`] in the camera view —
/// a function of the camera eye distance, not of the frustum — so a caster
/// outside the camera frustum has one too: the projected size of its
/// shadow on screen follows the distance of the caster from the eye about
/// as its own size does. A projected size in each light view (texel
/// density of a cascade, `k · r / d` of a spot or cube face) would let the
/// shadow map hold other triangles than the surface the camera shades, and
/// that surface would then shadow itself where the two disagree (acne on
/// the lit side, light leaking at the silhouette).
///
/// [`Renderer3D::set_shadow_lod`]: crate::Renderer3D::set_shadow_lod
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ShadowLod {
    /// Level 0 in every shadow view: the frame before #373. The surface of
    /// a coarse camera level lies inside its full-detail caster, so it can
    /// fall into its own shadow.
    Full,
    /// The camera level: casters the camera sees draw the triangles it
    /// shades (the default).
    #[default]
    Camera,
    /// One level coarser than the camera level (at most the coarsest): the
    /// fewest shadow triangles, with the self-shadowing mismatch of
    /// [`Self::Full`] in the other direction.
    Coarser,
}

impl ShadowLod {
    /// The shadow level of a caster whose camera level is `camera`, at most
    /// `top`.
    #[must_use]
    pub fn level(self, camera: u8, top: u8) -> u8 {
        match self {
            Self::Full => 0,
            Self::Camera => camera.min(top),
            Self::Coarser => camera.saturating_add(1).min(top),
        }
    }
}

/// [`LodSelection`] resolved against one perspective view: the eye and,
/// per boundary, the eye distances per unit of radius at which an instance
/// comes back from the coarser side (`near`) and leaves the finer side
/// (`far`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LodView {
    /// World-space eye of the view.
    eye: Vec3,
    /// `scale_L · (1 − h)` per boundary.
    near: [f32; LOD_BOUNDARIES],
    /// `scale_L · (1 + h)` per boundary.
    far: [f32; LOD_BOUNDARIES],
    /// Usable boundaries.
    boundaries: usize,
}

impl LodView {
    /// The levels of `selection` in the perspective `view_proj`. Returns
    /// `None` when no boundary is usable (without touching `view_proj`),
    /// or when `view_proj` is orthographic or degenerate and has no eye.
    #[must_use]
    pub fn of(selection: LodSelection, view_proj: &Mat4) -> Option<Self> {
        let (sizes, count) = selection.boundaries();
        if count == 0 {
            return None;
        }
        let (eye, scale) = perspective(view_proj)?;
        let band = selection.band();
        let mut view = Self {
            eye,
            near: [0.0; LOD_BOUNDARIES],
            far: [0.0; LOD_BOUNDARIES],
            boundaries: 0,
        };
        for &size in &sizes[..count] {
            let distance = size_scale(scale, size);
            if distance <= 0.0 {
                break;
            }
            view.near[view.boundaries] = distance * (1.0 - band);
            view.far[view.boundaries] = distance * (1.0 + band);
            view.boundaries += 1;
        }
        (view.boundaries > 0).then_some(view)
    }

    /// Levels this view selects between (usable boundaries plus one).
    #[must_use]
    pub const fn levels(&self) -> usize {
        self.boundaries + 1
    }

    /// World-space eye of the view.
    #[must_use]
    pub const fn eye(&self) -> Vec3 {
        self.eye
    }

    /// The near and the far limit of every boundary as the GPU culling
    /// uniform packs them (#126, step 2): one lane per boundary, `+inf`
    /// past the usable boundaries and in the last lane, so the kernel's
    /// unrolled comparisons never pass an unused boundary.
    #[must_use]
    pub fn limits(&self) -> ([f32; MAX_LOD_LEVELS], [f32; MAX_LOD_LEVELS]) {
        let mut near = [f32::INFINITY; MAX_LOD_LEVELS];
        let mut far = [f32::INFINITY; MAX_LOD_LEVELS];
        near[..self.boundaries].copy_from_slice(&self.near[..self.boundaries]);
        far[..self.boundaries].copy_from_slice(&self.far[..self.boundaries]);
        (near, far)
    }

    /// Level of the sphere at `center` with `radius` that drew with level
    /// `previous` in the last frame: the boundaries it lies beyond, each
    /// compared at `near` when `previous` is coarser than the boundary and
    /// at `far` otherwise, with the eye distance compared squared. A NaN
    /// or negative radius, and a center whose squared eye distance is not
    /// finite (a non-finite center, or one beyond the `f32` range), get
    /// level 0 (full detail), as such spheres are never culled either; an
    /// infinite radius passes no boundary.
    ///
    /// The GPU culling kernel evaluates the same products in the same
    /// order over [`Self::limits`].
    #[must_use]
    pub fn level(&self, center: Vec3, radius: f32, previous: u8) -> u8 {
        let offset = center - self.eye;
        let squared = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
        if !(radius >= 0.0 && squared < f32::INFINITY) {
            return 0;
        }
        let mut level = 0;
        for boundary in 0..self.boundaries {
            let scale = match usize::from(previous) > boundary {
                true => self.near[boundary],
                false => self.far[boundary],
            };
            let limit = scale * radius;
            level += u8::from(squared > limit * limit);
        }
        level
    }
}

#[cfg(test)]
mod tests;
