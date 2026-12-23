//! IES photometric atlas layout: a square float image of fixed-size slots.
//!
//! Every IES profile becomes one slot of a `1024×1024` `R32Float` texture:
//! `64` slots of `128×128` texels in an `8×8` grid. Slot 0 is the sentinel
//! "no profile" slot and holds a flat `1.0`, so a light without a profile
//! multiplies its radiance by exactly one. A slot's `x` axis is the
//! horizontal angle over a full turn and its `y` axis the vertical angle
//! over `0..=180` degrees; the shader maps a direction onto that rectangle.
//!
//! This crate owns the texel layout only (GPU-independent, like the rest of
//! the texture data): the LM-63 table and its interpolation live in
//! `ornis-assets`, the upload and slot bookkeeping in `ornis-render`.

/// Edge of the square atlas in texels.
pub const IES_ATLAS_SIZE: u32 = 1024;
/// Edge of one profile slot in texels.
pub const IES_SLOT_SIZE: u32 = 128;
/// Slots along one atlas axis (`IES_ATLAS_SIZE / IES_SLOT_SIZE`).
pub const IES_SLOTS_PER_AXIS: u32 = IES_ATLAS_SIZE / IES_SLOT_SIZE;
/// Slots in the atlas (`IES_SLOTS_PER_AXIS²`).
pub const IES_SLOT_COUNT: u32 = IES_SLOTS_PER_AXIS * IES_SLOTS_PER_AXIS;
/// Slot reserved for "this light has no profile": flat `1.0`.
pub const IES_NO_PROFILE_SLOT: u32 = 0;
/// Profiles the atlas can hold: every slot but the sentinel.
pub const IES_MAX_PROFILES: u32 = IES_SLOT_COUNT - 1;

/// One texel per slot coordinate is one `f32`: the image is single-channel.
const TEXELS: usize = IES_ATLAS_SIZE as usize * IES_ATLAS_SIZE as usize;
/// Centre of a texel in normalized slot coordinates.
const TEXEL_CENTRE: f32 = 0.5;

/// CPU side of the IES atlas: one `f32` per texel, row-major from the top.
///
/// Built by the renderer from parsed profiles and uploaded whole; the sentinel
/// slot is `1.0` everywhere so an atlas that was never filled is still the
/// exact no-op for lights without a profile.
#[derive(Debug, Clone, PartialEq)]
pub struct IesAtlasImage {
    texels: Vec<f32>,
}

impl Default for IesAtlasImage {
    fn default() -> Self {
        Self::sentinel()
    }
}

impl IesAtlasImage {
    /// Atlas with the sentinel slot only: every texel `1.0`.
    pub fn sentinel() -> Self {
        Self {
            texels: vec![1.0; TEXELS],
        }
    }

    /// Origin `(x, y)` of `slot` in texels, or `None` past
    /// [`IES_SLOT_COUNT`].
    pub fn slot_origin(slot: u32) -> Option<(u32, u32)> {
        if slot >= IES_SLOT_COUNT {
            return None;
        }
        let column = slot % IES_SLOTS_PER_AXIS;
        let row = slot / IES_SLOTS_PER_AXIS;
        Some((column * IES_SLOT_SIZE, row * IES_SLOT_SIZE))
    }

    /// Fills `slot` from `sample`, which receives the normalized
    /// coordinates of each texel centre: `(0..1)` horizontal over a full turn
    /// and `(0..1)` vertical over `0..=180` degrees.
    ///
    /// Returns `false` (writing nothing) for a slot past [`IES_SLOT_COUNT`].
    // qual:allow(iosp) reason: "one slot fill: the loop writes texels from the caller's sampler; the slot origin is the only bounds check"
    pub fn fill_slot(&mut self, slot: u32, mut sample: impl FnMut(f32, f32) -> f32) -> bool {
        let Some((origin_x, origin_y)) = Self::slot_origin(slot) else {
            return false;
        };
        for y in 0..IES_SLOT_SIZE {
            for x in 0..IES_SLOT_SIZE {
                let horizontal = (x as f32 + TEXEL_CENTRE) / IES_SLOT_SIZE as f32;
                let vertical = (y as f32 + TEXEL_CENTRE) / IES_SLOT_SIZE as f32;
                let value = sample(horizontal, vertical);
                let texel_x = origin_x + x;
                let texel_y = origin_y + y;
                self.texels[(texel_y * IES_ATLAS_SIZE + texel_x) as usize] = if value.is_finite() {
                    value.max(0.0)
                } else {
                    0.0
                };
            }
        }
        true
    }

    /// One texel of `slot` at its local `(x, y)`, `None` when either
    /// coordinate is outside the slot.
    // qual:allow(iosp) reason: "the local bounds check and one indexed read of the atlas row are the whole accessor"
    pub fn texel(&self, slot: u32, x: u32, y: u32) -> Option<f32> {
        if x >= IES_SLOT_SIZE || y >= IES_SLOT_SIZE {
            return None;
        }
        let (origin_x, origin_y) = Self::slot_origin(slot)?;
        Some(self.texels[((origin_y + y) * IES_ATLAS_SIZE + origin_x + x) as usize])
    }

    /// Raw texels, row-major from the top: the upload payload for an
    /// `R32Float` texture.
    pub fn texels(&self) -> &[f32] {
        &self.texels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_is_eight_by_eight_slots_of_128() {
        assert_eq!(IES_SLOTS_PER_AXIS, 8);
        assert_eq!(IES_SLOT_COUNT, 64);
        assert_eq!(IES_MAX_PROFILES, 63);
        assert_eq!(IesAtlasImage::slot_origin(0), Some((0, 0)));
        assert_eq!(IesAtlasImage::slot_origin(1), Some((128, 0)));
        assert_eq!(IesAtlasImage::slot_origin(8), Some((0, 128)));
        assert_eq!(IesAtlasImage::slot_origin(63), Some((896, 896)));
        assert_eq!(IesAtlasImage::slot_origin(64), None);
    }

    #[test]
    fn the_sentinel_is_flat_one_and_a_filled_slot_is_addressable() {
        let mut image = IesAtlasImage::sentinel();
        assert_eq!(image.texels().len(), TEXELS);
        assert!(image.texels().iter().all(|&t| t == 1.0));
        assert!(image.fill_slot(2, |h, v| h + v));
        // Corners of the slot: the first texel centre is (0.5/128).
        let first = 0.5 / 128.0;
        assert_eq!(image.texel(2, 0, 0), Some(first + first));
        assert_eq!(image.texel(2, 127, 127), Some(2.0 - first - first));
        assert_eq!(image.texel(1, 0, 0), Some(1.0));
        assert_eq!(image.texel(2, 128, 0), None);
        // Out-of-range slots write nothing.
        assert!(!image.fill_slot(64, |_, _| 0.0));
    }

    #[test]
    fn non_finite_and_negative_samples_are_sanitized() {
        let mut image = IesAtlasImage::sentinel();
        image.fill_slot(3, |h, _| if h < 0.5 { f32::NAN } else { -2.0 });
        assert_eq!(image.texel(3, 0, 0), Some(0.0));
        assert_eq!(image.texel(3, 127, 0), Some(0.0));
    }
}
