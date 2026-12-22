//! Where a walk reads the hierarchy it walks: the node records and the
//! tree, in two bindings of their own ([`Split`]) or packed into one
//! `u32` binding ([`Packed`]) — the meshlet culling's walk shares its
//! walk buffer with them, as a stage binds eight storage buffers at most.

use ornis_gpu_shader::ReadOnly;
use ornis_gpu_shader::Storage;
use ornis_gpu_shader::StorageAccess;

/// The node records (`NODE_WORDS` `f32`s per node) and the tree (`u32`s:
/// the nodes' links, the leaves' members) a walk reads.
pub trait Hierarchy: Copy {
    /// Word `word` of the node records.
    fn node_word(self, word: u32) -> f32;
    /// Word `word` of the tree.
    fn tree_word(self, word: u32) -> u32;
}

/// The node records and the tree, each in a binding of its own.
pub struct Split<'a, const NODES: u32, const TREE: u32> {
    /// The node records.
    pub nodes: &'a Storage<f32, 0, NODES, ReadOnly>,
    /// The tree.
    pub tree: &'a Storage<u32, 0, TREE, ReadOnly>,
}

impl<const NODES: u32, const TREE: u32> Clone for Split<'_, NODES, TREE> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<const NODES: u32, const TREE: u32> Copy for Split<'_, NODES, TREE> {}

impl<const NODES: u32, const TREE: u32> Hierarchy for Split<'_, NODES, TREE> {
    #[inline(always)]
    fn node_word(self, word: u32) -> f32 {
        self.nodes.load(word)
    }

    #[inline(always)]
    fn tree_word(self, word: u32) -> u32 {
        self.tree.load(word)
    }
}

/// The tree from word `0` of one `u32` binding, the node records' bits
/// from its word [`Self::nodes_at`]. A `u32` binding keeps every bit of
/// both; an `f32` one would not keep the tree's small words, which read as
/// subnormals a device may flush.
pub struct Packed<'a, const WORDS: u32, A: StorageAccess> {
    /// The binding.
    pub words: &'a Storage<u32, 0, WORDS, A>,
    /// The word of node `0`'s record.
    pub nodes_at: u32,
}

impl<const WORDS: u32, A: StorageAccess> Clone for Packed<'_, WORDS, A> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<const WORDS: u32, A: StorageAccess> Copy for Packed<'_, WORDS, A> {}

impl<const WORDS: u32, A: StorageAccess> Hierarchy for Packed<'_, WORDS, A> {
    #[inline(always)]
    fn node_word(self, word: u32) -> f32 {
        f32::from_bits(self.words.load(self.nodes_at + word))
    }

    #[inline(always)]
    fn tree_word(self, word: u32) -> u32 {
        self.words.load(word)
    }
}
