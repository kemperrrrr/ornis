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
        // After pruning, a stale handle with the same signature as its new
        // target is type-safe but names the wrong helper. Without remap, Naga
        // would not reject it (no call-typing error), so only the value or the
        // WGSL target name would catch the mistake.
        //
        // Arena before prune: [dead, live, twin] with live and twin having the
        // same signature (both `float -> float`). After removing dead and
        // shifting: [live, twin] = [new_live#0, new_twin#1].
        // Mapping: dead#0→None, live#1→new_live#0, twin#2→new_twin#1.
        //
        // A CallResult with the stale handle `old_twin#2` remaps to new_twin#1
        // (correct). But if the remap is skipped, old_twin#2 is an out-of-bounds
        // handle (new arena has only 2 entries) and Naga rejects it.
        //
        // For a silent mistake: a CallResult with stale old_live#1 (which also
        // exists as a valid index in the new arena) would stay as old_live#1,
        // but that now points to new_twin#1 instead of new_live#0 (same
        // signature, so the type system sees no error). The remap corrects it.

        let mut old_functions = naga::Arena::new();
        let _old_dead = old_functions.append(naga::Function::default(), naga::Span::default());
        let old_live = old_functions.append(naga::Function::default(), naga::Span::default());
        let _old_twin = old_functions.append(naga::Function::default(), naga::Span::default());

        let mut new_functions = naga::Arena::new();
        let new_live = new_functions.append(naga::Function::default(), naga::Span::default());
        let new_twin = new_functions.append(naga::Function::default(), naga::Span::default());

        // Mapping after pruning dead#0: old index → new index.
        let mapping = [None, Some(new_live), Some(new_twin)];

        // A CallResult with old_live#1 (stale on account of the prune,
        // misremembered from before dead was removed) is now in-bounds: index 1
        // exists in the new arena. Without remap, it names new_twin#1 (wrong but
        // type-safe). The remap fixes it to new_live#0.
        let mut func = naga::Function::default();
        let stale_live_expr = func.expressions.append(
            naga::Expression::CallResult(old_live),
            naga::Span::default(),
        );
        func.body.push(
            naga::Statement::Store {
                pointer: stale_live_expr,
                value: stale_live_expr,
            },
            naga::Span::default(),
        );

        remap_function(&mut func, &mapping);

        // After remap, the stale old_live#1 should map to new_live#0.
        match &func.expressions[stale_live_expr] {
            naga::Expression::CallResult(handle) => {
                assert_eq!(
                    *handle, new_live,
                    "stale old_live#1 should remap to new_live#0"
                );
            }
            other => panic!("expected CallResult, got {other:?}"),
        }
    }
}
