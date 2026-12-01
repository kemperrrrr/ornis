//! Drop helper functions that no surviving entry point can reach.
//!
//! Entries are lowered after the helpers they call, and a failed entry is rolled
//! back without rolling back those helpers. The module is therefore pruned before
//! validation and printing so a dead helper cannot fail an otherwise valid shader.

/// Keep only the functions an entry point can reach.
///
/// A Naga module has no function removal API, so the arena is rebuilt in its
/// original order and every `CallResult` is remapped. Unreachable functions are
/// exactly the helpers of an entry whose lowering was rolled back.
// qual:allow(iosp) reason: "reachability starts at the entry functions, then walks the arena to decide which helpers survive"
// qual:allow(complexity, error_handling) reason: "the remap expect documents an invariant of that walk, not an input error"
pub(super) fn prune_unreachable_functions(module: &mut naga::Module) {
    let count = module.functions.len();
    if count == 0 {
        return;
    }
    let mut reachable = vec![false; count];
    let mut stack: Vec<naga::Handle<naga::Function>> = Vec::new();
    for entry in &module.entry_points {
        collect_function_calls(&entry.function, &mut stack);
    }
    while let Some(function) = stack.pop() {
        let index = function.index();
        if reachable[index] {
            continue;
        }
        reachable[index] = true;
        collect_function_calls(&module.functions[function], &mut stack);
    }
    if reachable.iter().all(|live| *live) {
        return;
    }

    let mut old = module.functions.take();
    let mut mapping: Vec<Option<naga::Handle<naga::Function>>> = vec![None; count];
    let mut functions = naga::Arena::new();
    for (handle, function, span) in old.drain() {
        if reachable[handle.index()] {
            mapping[handle.index()] = Some(functions.append(function, span));
        }
    }
    for (_, function) in functions.iter_mut() {
        for (_, expression) in function.expressions.iter_mut() {
            if let naga::Expression::CallResult(callee) = expression {
                *callee =
                    mapping[callee.index()].expect("a reachable caller's callee is reachable");
            }
        }
    }
    module.functions = functions;
}

/// Push every callee handle in `function`'s body.
///
/// A value-returning call leaves an `Expression::CallResult`; a `void` call is
/// a `Statement::Call` with no expression, so both the expression arena and
/// the nested statement blocks have to be visited.
// qual:allow(iosp) reason: "the expression arena supplies value calls and the statement walk supplies void calls; both feed the same reachability stack"
fn collect_function_calls(
    function: &naga::Function,
    stack: &mut Vec<naga::Handle<naga::Function>>,
) {
    for (_, expression) in function.expressions.iter() {
        if let naga::Expression::CallResult(callee) = *expression {
            stack.push(callee);
        }
    }
    collect_block_calls(&function.body, stack);
}

// qual:allow(iosp) reason: "one recursive statement walk records every call site in nested blocks, ifs, switches and loops"
fn collect_block_calls(block: &naga::Block, stack: &mut Vec<naga::Handle<naga::Function>>) {
    for statement in block {
        match statement {
            naga::Statement::Call { function, .. } => stack.push(*function),
            naga::Statement::Block(block) => collect_block_calls(block, stack),
            naga::Statement::If { accept, reject, .. } => {
                collect_block_calls(accept, stack);
                collect_block_calls(reject, stack);
            }
            naga::Statement::Switch { cases, .. } => {
                for case in cases {
                    collect_block_calls(&case.body, stack);
                }
            }
            naga::Statement::Loop {
                body, continuing, ..
            } => {
                collect_block_calls(body, stack);
                collect_block_calls(continuing, stack);
            }
            _ => {}
        }
    }
}
