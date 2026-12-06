use crate::swc;

/// Iterates on a member path and return the segments in the given `path` vector
pub fn collect_member_path(node: &swc::ast::MemberExpr, path: &mut Vec<String>) -> bool {
    match &*node.obj {
        swc::ast::Expr::Ident(ident) => path.push(ident.sym.to_string()),
        swc::ast::Expr::Member(inner) => {
            if !collect_member_path(inner, path) {
                return false;
            }
        }
        _ => return false,
    }

    match &node.prop {
        swc::ast::MemberProp::Ident(prop) => {
            path.push(prop.sym.to_string());
            true
        }
        _ => false,
    }
}

/// It finds the root identifier of an object's field walking backwards
pub fn root_ident(node: &swc::ast::MemberExpr) -> Option<&swc::ast::Ident> {
    match &*node.obj {
        swc::ast::Expr::Ident(ident) => Some(ident),
        swc::ast::Expr::Member(inner) => root_ident(inner),
        _ => None,
    }
}
