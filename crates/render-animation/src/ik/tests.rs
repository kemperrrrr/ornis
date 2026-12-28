//! Host-side tests of the IK pre-pass: the generated WGSL validates, declares
//! every binding, and the attach staging patches the kept records. The
//! device-gated copies live in the `gpu` submodule.

mod gpu;

use super::attach::patch_attach_palettes;
use super::*;
use crate::skinning::{PALETTE_BYTE_SIZE, SkinJoint};
use ornis_animation::IK_ROOT_META_WORDS;

fn assert_valid_wgsl(name: &str, source: &str) {
    let module =
        naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{name} must parse: {e}"));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name} must validate: {e}"));
}

#[test]
fn the_kernel_validates_with_naga() {
    assert_valid_wgsl("ik", &wgsl_source());
}

#[test]
fn the_module_declares_every_binding() {
    use ornis_render_shaders::declared_bindings;
    let module = naga::front::wgsl::parse_str(&wgsl_source()).expect("ik module");
    let bindings = declared_bindings(&module);
    for binding in [
        ROOTS_BINDING,
        LOCALS_BINDING,
        SKELETON_BINDING,
        EFFECTORS_BINDING,
        SCRATCH_BINDING,
        PALETTES_BINDING,
        SLOTS_BINDING,
        PER_OBJECTS_BINDING,
    ] {
        assert!(
            bindings.contains(&(0, binding)),
            "missing binding {binding}"
        );
    }
    assert!(wgsl_source().contains(&format!("fn {IK_ENTRY}(")));
    assert!(wgsl_source().contains(&format!("fn {}(", history::HISTORY_ENTRY_PREVIOUS)));
    assert!(wgsl_source().contains(&format!("fn {}(", history::HISTORY_ENTRY_PUBLISH)));
}

#[test]
fn attachment_slots_patch_and_unresolved_ones_drop() {
    use ornis_animation::{
        IK_ATTACH_SLOT, IK_ATTACH_WORDS, IK_NODE_ATTACH_COUNT, IK_NODE_ATTACH_OFFSET, IK_NODE_WORDS,
    };
    use ornis_core::Entity;
    let node_offset = 8u32;
    let kept = Entity::new(3);
    let dropped = Entity::new(4);
    let mut nodes = vec![0u32; (IK_NODE_WORDS + 2 * IK_ATTACH_WORDS) as usize];
    nodes[IK_NODE_ATTACH_OFFSET as usize] = node_offset + IK_NODE_WORDS;
    nodes[IK_NODE_ATTACH_COUNT as usize] = 2;
    nodes[IK_NODE_WORDS as usize + IK_ATTACH_SLOT as usize] = 5;
    nodes[(IK_NODE_WORDS + IK_ATTACH_WORDS) as usize + IK_ATTACH_SLOT as usize] = 6;
    let mut roots = vec![0u32; IK_ROOT_META_WORDS as usize];
    roots[META_NODE_OFFSET as usize] = node_offset;
    roots[META_NODE_COUNT as usize] = 1;
    let entry = IkEntry {
        roots,
        nodes,
        attach_targets: vec![kept, dropped],
        ..Default::default()
    };
    let mut slots = std::collections::HashMap::new();
    slots.insert(kept, 7u32);
    let patched = entry.nodes_with_slots(&slots);
    assert_eq!(
        patched[IK_NODE_ATTACH_COUNT as usize], 1,
        "only the resolved attachment survives"
    );
    assert_eq!(
        patched[IK_NODE_ATTACH_OFFSET as usize],
        node_offset + IK_NODE_WORDS,
        "the kept record moves to the attachment block"
    );
    assert_eq!(
        patched[(IK_NODE_WORDS + IK_ATTACH_SLOT) as usize],
        7,
        "the slot is the staged one, not the extracted guess"
    );
}

/// The palette fields land on the kept attach records only, in the list's
/// order: a non-skinned record keeps its zero target and the node block is
/// untouched.
#[test]
fn patch_attach_palettes_writes_the_kept_records_in_order() {
    use ornis_animation::{IK_ATTACH_JOINTS, IK_ATTACH_PALETTE, IK_ATTACH_WORDS, IK_NODE_WORDS};
    let node_count = 1usize;
    let mut nodes = vec![0u32; node_count * IK_NODE_WORDS as usize + 2 * IK_ATTACH_WORDS as usize];
    let attach_at =
        |index: usize| node_count * IK_NODE_WORDS as usize + index * IK_ATTACH_WORDS as usize;
    let first = AttachStage {
        entity: ornis_core::Entity::new(1),
        instance_slot: 4,
        palette: Some(AttachPalette { slot: 7, joints: 3 }),
    };
    let mut second = first;
    second.entity = ornis_core::Entity::new(2);
    second.instance_slot = 5;
    second.palette = None;
    let targets = [first, second];
    patch_attach_palettes(&mut nodes, node_count, &targets);
    assert_eq!(nodes[attach_at(0) + IK_ATTACH_PALETTE as usize], 7);
    assert_eq!(nodes[attach_at(0) + IK_ATTACH_JOINTS as usize], 3);
    assert_eq!(
        nodes[attach_at(1) + IK_ATTACH_PALETTE as usize],
        0,
        "a non-skinned target keeps the per-object patch"
    );
    assert_eq!(nodes[attach_at(1) + IK_ATTACH_JOINTS as usize], 0);
    assert!(
        nodes[..node_count * IK_NODE_WORDS as usize]
            .iter()
            .all(|word| *word == 0),
        "the node block is not touched"
    );
}

#[test]
// qual:allow(test_quality, no_sut) reason: "the constants are the subject: the test asserts the documented palette geometry"
fn palette_words_match_the_skin_joint_layout() {
    // The kernel writes one `SkinJoint` per joint: matrix then normal
    // matrix, 32 words, 128 joints per 16 KiB slot.
    assert_eq!(
        PALETTE_JOINT_WORDS * 4,
        std::mem::size_of::<SkinJoint>() as u32
    );
    assert_eq!(PALETTE_SLOT_WORDS * 4, PALETTE_BYTE_SIZE as u32);
    assert_eq!(PALETTE_JOINT_WORDS * 128, PALETTE_SLOT_WORDS);
    // The scratch stride holds the working local, the FK frame and the
    // model matrix; per root the aim follows.
    const { assert!(SCRATCH_JOINT_WORDS >= 20 + 16) };
    const { assert!(SCRATCH_AIM_WORDS >= 16) };
    // The per-object record the node stage patches is the renderer's.
    assert_eq!(
        PER_OBJECT_WORDS as usize * 4,
        std::mem::size_of::<ornis_render_core::PerObjectGpu>()
    );
    assert_eq!(
        std::mem::offset_of!(ornis_render_core::PerObjectGpu, normal_matrix) as u32 / 4,
        PER_OBJECT_NORMAL
    );
}

#[test]
fn staged_roots_patch_slots_without_mutating_the_source() {
    let entry = IkEntry {
        roots: vec![u32::MAX; IK_ROOT_META_WORDS as usize],
        ..Default::default()
    };
    let patched = stage_roots(&entry, &[9, 4]);
    assert_eq!(patched[META_SLOT_COUNT as usize], 2);
    assert_eq!(patched[META_SLOT_LIST_OFFSET as usize], 0);
    assert_eq!(patched[META_PALETTE_SLOT as usize], 9);
    assert_eq!(entry.roots[META_SLOT_COUNT as usize], u32::MAX);
    assert_eq!(stage_roots(&entry, &[]), entry.roots);
    let short = IkEntry {
        roots: vec![1],
        ..Default::default()
    };
    assert_eq!(stage_roots(&short, &[9]), short.roots);
}
