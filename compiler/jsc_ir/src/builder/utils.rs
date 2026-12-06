use jsc_abi::JSValue;
use jsc_ast::swc::ast::{
    BinaryOp, Decl, Expr, Lit, ModuleDecl, ModuleItem, Stmt, UnaryOp, VarDeclarator,
};

const MEMBER_FUNCTION_SEPARATOR: &str = "$";

pub(crate) fn member_function_name(path: &[String]) -> String {
    path.join(MEMBER_FUNCTION_SEPARATOR)
}

pub(crate) fn const_eval(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Lit(lit) => match lit {
            Lit::Bool(b) => Some(JSValue::from(b.value).as_f64()),
            Lit::Num(n) => Some(n.value),
            _ => None,
        },
        Expr::Paren(p) => const_eval(&p.expr),
        Expr::Unary(u) if u.op == UnaryOp::Bang => {
            let operand = JSValue::from_f64(const_eval(&u.arg)?);
            Some(JSValue::from(!operand.to_boolean()).as_f64())
        }
        Expr::Bin(b) => {
            let (l, r) = (const_eval(&b.left)?, const_eval(&b.right)?);
            match b.op {
                BinaryOp::Add => Some(l + r),
                BinaryOp::Sub => Some(l - r),
                BinaryOp::Mul => Some(l * r),
                BinaryOp::Div => Some(l / r),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_const_init(decl: &VarDeclarator) -> bool {
    decl.init.as_deref().is_none_or(|e| const_eval(e).is_some())
}

/// Filter the AST nodes that have to be built in pass 1 or 2
pub fn is_pass_one(item: &ModuleItem) -> bool {
    match item {
        ModuleItem::Stmt(Stmt::Decl(Decl::Fn(_))) => true,
        ModuleItem::Stmt(Stmt::Decl(Decl::Var(v))) => v.decls.iter().all(is_const_init),
        ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(e)) => {
            is_pass_one(&ModuleItem::Stmt(Stmt::Decl(e.decl.clone())))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use jsc_ast::parser::Parser;
    use jsc_ast::swc::common::errors::Handler;
    use jsc_ast::swc::common::{SourceMap, sync::Lrc};

    use super::*;

    /// Parse `source` and return `is_pass_one` for each top level item
    fn pass_one_items(source: &str) -> Vec<bool> {
        let source_map: Lrc<SourceMap> = Default::default();
        let handler = Handler::with_emitter_writer(Box::new(Vec::new()), Some(source_map.clone()));

        let module = Parser::new(source_map, &handler)
            .parse_module_with_source("test.js", source)
            .expect("source should parse");

        module.body.iter().map(is_pass_one).collect()
    }

    #[test]
    fn function_declarations_are_pass_one() {
        assert_eq!(pass_one_items("function f() {}"), [true]);
    }

    #[test]
    fn constant_variables_are_pass_one() {
        assert_eq!(
            pass_one_items("const a = 10; const b = (1 + 2) * 3; let c;"),
            [true, true, true]
        );
    }

    #[test]
    fn non_constant_variables_are_pass_two() {
        assert_eq!(
            pass_one_items("const a = { x: 1 }; const b = f(); const c = a;"),
            [false, false, false]
        );
    }
}
