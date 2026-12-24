//! Host ↔ kernel layout parity of the GPU-IK contract: the shader crate's
//! copy of the word layout (`ornis_gpu_ik::layout`) and the render side's
//! (`ornis_render::ik`) must be the same numbers, or the WGSL reads words the
//! host never wrote.
//!
//! Compile-time assertions: this test target has no runtime test, a mismatch
//! fails the build of the target instead.

const _: () = {
    use ornis_gpu_ik::layout as kernel;
    use ornis_render::ik as host;
    // The history source block: header words then the slot mapping.
    assert!(host::HISTORY_SOURCE_WORDS == kernel::HISTORY_SOURCE_WORDS);
    assert!(host::HISTORY_SOURCE_COUNT == kernel::HISTORY_SOURCE_COUNT);
    assert!(host::HISTORY_SOURCE_ORDER_KEPT == kernel::HISTORY_SOURCE_ORDER_KEPT);
    assert!(host::HISTORY_SOURCE_GENERATION == kernel::HISTORY_SOURCE_GENERATION);
    assert!(host::HISTORY_SOURCE_MAPPING == kernel::HISTORY_SOURCE_MAPPING);
    assert!(host::HISTORY_SLOT_NONE == kernel::HISTORY_SLOT_NONE);
    // The per-object record the node and history stages patch.
    assert!(host::PER_OBJECT_WORDS == kernel::PER_OBJECT_WORDS);
    assert!(host::PER_OBJECT_MODEL == kernel::PER_OBJECT_MODEL);
    assert!(host::PER_OBJECT_NORMAL == kernel::PER_OBJECT_NORMAL);
    assert!(host::PER_OBJECT_PREVIOUS_MODEL == kernel::PER_OBJECT_PREVIOUS_MODEL);
    // Palette and scratch geometry.
    assert!(host::PALETTE_SLOT_WORDS == kernel::PALETTE_SLOT_WORDS);
    assert!(host::PALETTE_JOINT_WORDS == kernel::PALETTE_JOINT_WORDS);
    assert!(host::SCRATCH_JOINT_WORDS == kernel::SCRATCH_JOINT_WORDS);
    // Root record fields the staging code addresses by word.
    assert!(host::META_MODELS_OFFSET == kernel::META_MODELS_OFFSET);
    assert!(host::META_JOINT_COUNT == kernel::META_JOINT_COUNT);
    assert!(host::META_PALETTE_SLOT == kernel::META_PALETTE_SLOT);
    assert!(host::META_SLOT_LIST_OFFSET == kernel::META_SLOT_LIST_OFFSET);
    assert!(host::META_SLOT_COUNT == kernel::META_SLOT_COUNT);
    assert!(host::META_RAGDOLL_ENABLED == kernel::META_RAGDOLL_ENABLED);
    assert!(host::META_NODE_OFFSET == kernel::META_NODE_OFFSET);
    assert!(host::META_NODE_COUNT == kernel::META_NODE_COUNT);
    assert!(host::META_ATTACH_COUNT == kernel::META_ATTACH_COUNT);
    // The history entries bind at the main pass's slots (different buffers).
    assert!(host::HISTORY_SOURCE_BINDING == kernel::HISTORY_SOURCE);
    assert!(host::HISTORY_MODELS_BINDING == kernel::HISTORY_MODELS);
};
