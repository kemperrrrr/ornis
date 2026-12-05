//! Expression builder helpers extracted to reduce expr.rs size.

use super::lowerer::Lowerer;
use naga::MathFunction;

impl<'a, 'b> Lowerer<'a, 'b> {
    /// Convert a `u32` word to `f32` using `as` cast.
    pub(crate) fn word_to_float(
        &mut self,
        out: &mut naga::Block,
        value: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::As {
                expr: value,
                target: naga::Scalar {
                    kind: naga::ScalarKind::Float,
                    width: crate::lower::SCALAR_WIDTH,
                },
            },
        )
    }

    /// One `naga::Expression::Math` node; the four AST fields are otherwise
    /// repeated at every call site.
    pub(crate) fn math_expr(
        &mut self,
        out: &mut naga::Block,
        fun: MathFunction,
        arg: naga::Handle<naga::Expression>,
        arg1: Option<naga::Handle<naga::Expression>>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::Math {
                fun,
                arg,
                arg1,
                arg2: None,
                arg3: None,
            },
        )
    }

    /// One `naga::Expression::Select` node.
    pub(crate) fn select_expr(
        &mut self,
        out: &mut naga::Block,
        condition: naga::Handle<naga::Expression>,
        accept: naga::Handle<naga::Expression>,
        reject: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::Select {
                condition,
                accept,
                reject,
            },
        )
    }

    /// A fresh local variable of type `ty`.
    pub(crate) fn local_variable(
        &mut self,
        name: &str,
        ty: naga::Handle<naga::Type>,
    ) -> naga::Handle<naga::LocalVariable> {
        self.func.local_variables.append(
            naga::LocalVariable {
                name: Some(name.to_string()),
                ty,
                init: None,
            },
            naga::Span::default(),
        )
    }

    /// `var = value` for a local variable.
    pub(crate) fn store_local(
        &mut self,
        out: &mut naga::Block,
        var: naga::Handle<naga::LocalVariable>,
        value: naga::Handle<naga::Expression>,
    ) {
        let pointer = self.expr(out, naga::Expression::LocalVariable(var));
        out.push(
            naga::Statement::Store { pointer, value },
            naga::Span::default(),
        );
    }

    /// Read a local variable back.
    pub(crate) fn load_local(
        &mut self,
        out: &mut naga::Block,
        var: naga::Handle<naga::LocalVariable>,
    ) -> naga::Handle<naga::Expression> {
        let pointer = self.expr(out, naga::Expression::LocalVariable(var));
        self.expr(out, naga::Expression::Load { pointer })
    }

    /// One `naga::Expression::Math` node with two operands.
    pub(crate) fn math_binary(
        &mut self,
        out: &mut naga::Block,
        fun: MathFunction,
        arg: naga::Handle<naga::Expression>,
        arg1: naga::Handle<naga::Expression>,
    ) -> naga::Handle<naga::Expression> {
        self.expr(
            out,
            naga::Expression::Math {
                fun,
                arg,
                arg1: Some(arg1),
                arg2: None,
                arg3: None,
            },
        )
    }
}
