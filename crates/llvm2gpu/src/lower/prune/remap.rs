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

#[cfg(test)]
mod tests {
    use super::{remap_block_calls, remap_function};

    #[test]
    fn remap_walks_switch_cases_and_loop_continuing() {
        let mut old_functions = naga::Arena::new();
        let old_switch = old_functions.append(naga::Function::default(), naga::Span::default());
        let old_body = old_functions.append(naga::Function::default(), naga::Span::default());
        let old_continuing = old_functions.append(naga::Function::default(), naga::Span::default());

        let mut new_functions = naga::Arena::new();
        let new_switch = new_functions.append(naga::Function::default(), naga::Span::default());
        let new_body = new_functions.append(naga::Function::default(), naga::Span::default());
        let new_continuing = new_functions.append(naga::Function::default(), naga::Span::default());
        let mapping = [Some(new_switch), Some(new_body), Some(new_continuing)];

        let call = |function| naga::Statement::Call {
            function,
            arguments: Vec::new(),
            result: None,
        };
        let mut switch_body = naga::Block::new();
        switch_body.push(call(old_switch), naga::Span::default());
        let mut loop_body = naga::Block::new();
        loop_body.push(call(old_body), naga::Span::default());
        let mut continuing = naga::Block::new();
        continuing.push(call(old_continuing), naga::Span::default());

        let mut expressions = naga::Arena::new();
        let selector = expressions.append(
            naga::Expression::Literal(naga::Literal::U32(0)),
            naga::Span::default(),
        );
        let mut block = naga::Block::new();
        block.push(
            naga::Statement::Switch {
                selector,
                cases: vec![naga::SwitchCase {
                    value: naga::SwitchValue::U32(0),
                    body: switch_body,
                    fall_through: false,
                }],
            },
            naga::Span::default(),
        );
        block.push(
            naga::Statement::Loop {
                body: loop_body,
                continuing,
                break_if: None,
            },
            naga::Span::default(),
        );

        remap_block_calls(&mut block, &mapping);

        match &block[0] {
            naga::Statement::Switch { cases, .. } => match &cases[0].body[0] {
                naga::Statement::Call { function, .. } => assert_eq!(*function, new_switch),
                other => panic!("expected a switch call, got {other:?}"),
            },
            other => panic!("expected a switch, got {other:?}"),
        }
        match &block[1] {
            naga::Statement::Loop {
                body, continuing, ..
            } => {
                match &body[0] {
                    naga::Statement::Call { function, .. } => assert_eq!(*function, new_body),
                    other => panic!("expected a loop-body call, got {other:?}"),
                }
                match &continuing[0] {
                    naga::Statement::Call { function, .. } => {
                        assert_eq!(*function, new_continuing);
                    }
                    other => panic!("expected a continuing call, got {other:?}"),
                }
            }
            other => panic!("expected a loop, got {other:?}"),
        }
    }

    #[test]
    fn stale_same_signature_calls_are_remapped() {
        // After pruning, a stale handle can point to a different survivor
        // occupying its old index. Without remap, the old index name is
        // preserved but names the new occupant. The remap corrects the target
        // to the right survivor.
        //
        // Arena before prune: [dead, live, twin] where dead is pruned.
        // After shifting: [live, twin] = [new_live#0, new_twin#1].
        // Mapping: dead#0→None, live#1→new_live#0, twin#2→new_twin#1.
        //
        // A stale old_live#1: without remap, it stays old_live#1, which indexes
        // into the new arena at [1] and names new_twin#1 (silent substitution
        // by index). With remap, it becomes new_live#0 (correct).
        // A stale old_twin#2: without remap, it's out-of-bounds (new arena has
        // only 2 entries). Both CallResult and void Call are tested to be
        // remapped correctly.

        let mut old_functions = naga::Arena::new();
        let _old_dead = old_functions.append(naga::Function::default(), naga::Span::default());
        let old_live = old_functions.append(naga::Function::default(), naga::Span::default());
        let old_twin = old_functions.append(naga::Function::default(), naga::Span::default());

        let mut new_functions = naga::Arena::new();
        let new_live = new_functions.append(naga::Function::default(), naga::Span::default());
        let new_twin = new_functions.append(naga::Function::default(), naga::Span::default());

        // Mapping after pruning dead#0: old index → new index.
        let mapping = [None, Some(new_live), Some(new_twin)];

        let mut func = naga::Function::default();

        // A CallResult with stale old_live#1: without remap, it names
        // new_twin#1 (wrong but in-bounds). The remap must fix it to new_live#0.
        let stale_live_expr = func.expressions.append(
            naga::Expression::CallResult(old_live),
            naga::Span::default(),
        );
        // Also test that a Statement::Call with stale old_twin#2 is remapped
        // from out-of-bounds to new_twin#1.
        func.body.push(
            naga::Statement::Call {
                function: old_twin,
                arguments: Vec::new(),
                result: None,
            },
            naga::Span::default(),
        );

        // Before remap: stale old_live#1 would name new_twin#1 (index 1 exists).
        assert_eq!(
            old_live.index(),
            1,
            "old_live should be at index 1 before remap"
        );
        assert_eq!(
            new_twin.index(),
            1,
            "new_twin should be at index 1 in the new arena"
        );

        remap_function(&mut func, &mapping);

        // After remap: old_live#1 should map to new_live#0 (not new_twin#1).
        match &func.expressions[stale_live_expr] {
            naga::Expression::CallResult(handle) => {
                assert_eq!(
                    *handle, new_live,
                    "stale old_live#1 should remap to new_live#0, not stay as index 1"
                );
            }
            other => panic!("expected CallResult, got {other:?}"),
        }

        // The void call with old_twin#2 should also remap to new_twin#1.
        match &func.body[0] {
            naga::Statement::Call { function, .. } => {
                assert_eq!(
                    *function, new_twin,
                    "void call with old_twin#2 should remap to new_twin#1"
                );
            }
            other => panic!("expected Call statement, got {other:?}"),
        }
    }
}
