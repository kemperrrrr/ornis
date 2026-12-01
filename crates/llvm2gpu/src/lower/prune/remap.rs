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
    use super::remap_block_calls;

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
}
