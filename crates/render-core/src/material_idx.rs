//! Material table index newtype shared by render passes and extraction.

/// Index into the deduplicated material table.
///
/// Newtype over `u32` so material indices never mix with texture handles
/// or entity ids at the type level. The GPU ABI erases `repr(transparent)`
/// wrappers, so GPU records and shader interfaces spell it directly.
#[repr(transparent)]
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    bytemuck::Pod,
    bytemuck::Zeroable,
)]
pub struct MaterialIdx(u32);

impl MaterialIdx {
    /// Bit where the receiver layer starts in the packed id.
    pub const LAYER_SHIFT: u32 = ornis_gpu_abi::material_id::LAYER_SHIFT;
    /// Mask of the material table index inside the packed id.
    pub const INDEX_MASK: u32 = ornis_gpu_abi::material_id::INDEX_MASK;
    /// Mask of the receiver layer inside the packed id.
    pub const LAYER_MASK: u32 = ornis_gpu_abi::material_id::LAYER_MASK;

    /// Wraps a raw `u32` material table index.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Packs a material table index with the receiver layer.
    ///
    /// The g-buffer stores this word in the `R16Uint` material-id target:
    /// twelve bits index the material table (4095 entries, see
    /// [`Self::INDEX_MASK`]) and four bits name the layer a mask (like a
    /// decal's receiver mask) tests. Out-of-range values are masked, so a
    /// debug build asserts on authoring mistakes (a layer above
    /// [`Self::LAYER_MASK`] would silently wrap to another layer).
    pub const fn with_layer(index: u32, layer: u32) -> Self {
        debug_assert!(
            layer <= Self::LAYER_MASK,
            "receiver layer out of range (max 15)"
        );
        Self(((layer & Self::LAYER_MASK) << Self::LAYER_SHIFT) | (index & Self::INDEX_MASK))
    }

    /// Raw packed `u32` as the GPU reads it.
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// Material index as `usize` for table lookups (layer bits stripped).
    pub const fn index(self) -> usize {
        (self.0 & Self::INDEX_MASK) as usize
    }

    /// Receiver layer of the object (`0..=15`).
    pub const fn layer(self) -> u32 {
        (self.0 >> Self::LAYER_SHIFT) & Self::LAYER_MASK
    }
}

impl From<u32> for MaterialIdx {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

impl From<usize> for MaterialIdx {
    fn from(v: usize) -> Self {
        Self(v as u32)
    }
}

impl From<MaterialIdx> for u32 {
    fn from(h: MaterialIdx) -> Self {
        h.0
    }
}

impl From<MaterialIdx> for usize {
    fn from(h: MaterialIdx) -> Self {
        h.0 as usize
    }
}
