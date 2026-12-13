//! Layout of the packed material-id g-buffer word.
//!
//! The host packs a material table index with the object's receiver layer
//! (`MaterialIdx::with_layer` in `ornis-render`); the g-buffer stores the
//! whole word in its `R16Uint` material-id target, lighting masks the index
//! back out, and a mask pass (a decal's receiver mask, say) tests the layer.
//!
//! # Why 12 + 4 bits in one `R16Uint`
//!
//! The material-id target already exists and is the only integer channel the
//! g-buffer carries; a separate layer target would cost another attachment
//! (a byte per sample plus its own 4x resolve) for four bits. Twelve bits
//! index 4095 materials (the default material budget is 64) and four bits
//! name sixteen layers. Revisit the split when a scene needs more than 4095
//! distinct materials or more than sixteen layers: the id then moves to
//! `R32Uint` or the layer gets its own channel, both frame-plan format
//! changes.
//!
//! The constants are here so the host and every shader that splits the word
//! share one definition.

/// Bit where the receiver layer starts.
pub const LAYER_SHIFT: u32 = 12;

/// Mask of the material table index.
pub const INDEX_MASK: u32 = (1 << LAYER_SHIFT) - 1;

/// Mask of the receiver layer (four bits, sixteen layers).
pub const LAYER_MASK: u32 = 0xF;
