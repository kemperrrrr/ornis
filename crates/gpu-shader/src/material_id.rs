//! Layout of the packed material-id g-buffer word.
//!
//! The host packs a material table index with the object's receiver layer
//! (`MaterialIdx::with_layer` in `ornis-render`); the g-buffer stores the
//! whole word in its `R16Uint` material-id target, lighting masks the index
//! back out, and a mask pass (a decal's receiver mask, say) tests the layer.
//!
//! The constants are here so the host and every shader that splits the word
//! share one definition.

/// Bit where the receiver layer starts.
pub const LAYER_SHIFT: u32 = 12;

/// Mask of the material table index.
pub const INDEX_MASK: u32 = (1 << LAYER_SHIFT) - 1;

/// Mask of the receiver layer (four bits, sixteen layers).
pub const LAYER_MASK: u32 = 0xF;
