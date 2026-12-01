//! Remap Naga function handles after pruning rebuilt the arena.

/// Rewrite every call in one function after the arena has moved.
///
/// A value call has both a `CallResult` expression and a `Statement::Call`;
/// a void call has only the statement. Entries live outside `module.functions`,
/// so they need the same walk as helpers.
// qual:allow(iosp) reason: "the pass is two arena walks and a remap call; the remapping is the logic"
pub(super) fn remap_function(
    function: &mut naga::Function,
    mapping: &[Option<naga::Handle<naga::Function>>],
) {
    for (_, expression) in function.expressions.iter_mut() {
        if let naga::Expression::CallResult(callee) = expression {
            *callee = remapped(*callee, mapping);
        }
    }
    remap_block_calls(&mut function.body, mapping);
}

/// Rewrite the `Statement::Call` in `block` and every block nested in it.
// qual:allow(iosp) reason: "one recursive statement walk rewrites every call site in nested blocks, ifs, switches and loops"
fn remap_block_calls(block: &mut naga::Block, mapping: &[Option<naga::Handle<naga::Function>>]) {
    for statement in block.iter_mut() {
        match statement {
            naga::Statement::Call { function, .. } => {
                *function = remapped(*function, mapping);
            }
            naga::Statement::Block(block) => remap_block_calls(block, mapping),
            naga::Statement::If { accept, reject, .. } => {
                remap_block_calls(accept, mapping);
                remap_block_calls(reject, mapping);
            }
            naga::Statement::Switch { cases, .. } => {
                for case in cases {
                    remap_block_calls(&mut case.body, mapping);
                }
            }
            naga::Statement::Loop {
                body, continuing, ..
            } => {
                remap_block_calls(body, mapping);
                remap_block_calls(continuing, mapping);
            }
            _ => {}
        }
    }
}

/// The new handle for a callee that the reachability walk kept.
fn remapped(
    callee: naga::Handle<naga::Function>,
    mapping: &[Option<naga::Handle<naga::Function>>],
) -> naga::Handle<naga::Function> {
    mapping[callee.index()].expect("a reachable caller's callee is reachable")
}
