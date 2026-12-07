use jsc_ast::swc::ast::CallExpr;
use jsc_ast::swc::visit::Visit;
use jsc_symbol_table::{ScopeKind, SymbolKind};

use crate::static_analyzer::StaticAnalyzer;
use jsc_ast::utils::collect_member_path;

const GLOBAL_IDENTS: [&str; 1] = ["NaN"];

impl<'a> Visit for StaticAnalyzer<'a> {
    fn visit_module(&mut self, node: &jsc_ast::swc::ast::Module) {
        let filename = self.source_map.span_to_filename(node.span).to_string();
        let prelude_name = filename.strip_prefix("jsc://").map(str::to_string);

        let scope = self.symbol_table.enter_scope(if prelude_name.is_some() {
            ScopeKind::PreludeNamespace
        } else {
            ScopeKind::Module
        });

        self.visit_module_items(&node.body);

        self.symbol_table.leave_scope();

        if let Some(name) = prelude_name {
            self.symbol_table.declare_namespace(&name, node.span, scope);
        }
    }

    fn visit_module_items(&mut self, node: &[jsc_ast::swc::ast::ModuleItem]) {
        for item in node {
            self.visit_module_item(item);
        }
    }

    fn visit_module_item(&mut self, node: &jsc_ast::swc::ast::ModuleItem) {
        match node {
            jsc_ast::swc::ast::ModuleItem::ModuleDecl(module_decl) => {
                self.visit_module_decl(module_decl)
            }
            jsc_ast::swc::ast::ModuleItem::Stmt(stmt) => self.visit_stmt(stmt),
        }
    }

    fn visit_module_decl(&mut self, node: &jsc_ast::swc::ast::ModuleDecl) {
        match node {
            jsc_ast::swc::ast::ModuleDecl::ExportNamed(_) => {}
            jsc_ast::swc::ast::ModuleDecl::ExportDecl(export_decl) => {
                self.visit_export_decl(export_decl)
            }
            _ => {}
        }
    }

    fn visit_stmts(&mut self, node: &[jsc_ast::swc::ast::Stmt]) {
        for stmt in node {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&mut self, node: &jsc_ast::swc::ast::Stmt) {
        match node {
            jsc_ast::swc::ast::Stmt::Decl(decl) => self.visit_decl(decl),
            jsc_ast::swc::ast::Stmt::Expr(expr_stmt) => self.visit_expr_stmt(expr_stmt),
            jsc_ast::swc::ast::Stmt::If(if_stmt) => {
                self.visit_expr(&if_stmt.test);
                self.visit_stmt(&if_stmt.cons);
                if let Some(alt) = &if_stmt.alt {
                    self.visit_stmt(alt);
                }
            }
            jsc_ast::swc::ast::Stmt::Block(block) => self.visit_stmts(&block.stmts),
            jsc_ast::swc::ast::Stmt::Return(ret) => {
                if let Some(arg) = &ret.arg {
                    self.visit_expr(arg);
                }
            }
            _ => {}
        }
    }

    fn visit_expr_stmt(&mut self, node: &jsc_ast::swc::ast::ExprStmt) {
        self.visit_expr(&node.expr);
    }

    fn visit_assign_expr(&mut self, node: &jsc_ast::swc::ast::AssignExpr) {
        let Some(member) = node.left.as_simple().and_then(|simple| simple.as_member()) else {
            return;
        };

        if let Some(owner) = self.property_owner(member) {
            self.visit_member_assign(owner, member, &node.right)
        }
    }

    fn visit_expr(&mut self, node: &jsc_ast::swc::ast::Expr) {
        match node {
            jsc_ast::swc::ast::Expr::Ident(ident) => self.visit_ident(ident),
            jsc_ast::swc::ast::Expr::Assign(assign_expr) => self.visit_assign_expr(assign_expr),
            jsc_ast::swc::ast::Expr::Unary(unary_expr) => self.visit_expr(&unary_expr.arg),
            jsc_ast::swc::ast::Expr::Call(call_expr) => self.visit_call_expr(call_expr),
            jsc_ast::swc::ast::Expr::Member(member_expr) => self.visit_member_expr(member_expr),
            jsc_ast::swc::ast::Expr::Object(object_lit) => self.visit_object_lit(object_lit),
            jsc_ast::swc::ast::Expr::This(this_expr) => self.visit_this_expr(this_expr),
            jsc_ast::swc::ast::Expr::Arrow(arrow_expr) => match &*arrow_expr.body {
                jsc_ast::swc::ast::ArrowFunctionBody::FunctionBody(block) => {
                    self.visit_stmts(&block.stmts)
                }
                jsc_ast::swc::ast::ArrowFunctionBody::Expr(expr) => self.visit_expr(expr),
            },
            jsc_ast::swc::ast::Expr::Bin(bin_expr) => {
                self.visit_expr(&bin_expr.left);
                self.visit_expr(&bin_expr.right);
            }
            _ => {}
        }
    }

    fn visit_member_expr(&mut self, node: &jsc_ast::swc::ast::MemberExpr) {
        let mut path: Vec<String> = Vec::new();

        collect_member_path(node, &mut path);

        if self.symbol_table.add_nested_reference(&path).is_err() {
            self.error(
                node.span,
                &format!("Property \"{}\" not found", path.join(".")),
            );
        }
    }

    fn visit_object_lit(&mut self, node: &jsc_ast::swc::ast::ObjectLit) {
        self.visit_object_lit_with_owner(node, None);
    }

    fn visit_export_decl(&mut self, node: &jsc_ast::swc::ast::ExportDecl) {
        self.visit_decl(&node.decl);
    }

    fn visit_prop_or_spread(&mut self, node: &jsc_ast::swc::ast::PropOrSpread) {
        match node {
            jsc_ast::swc::ast::PropOrSpread::Spread(_) => {}
            jsc_ast::swc::ast::PropOrSpread::Prop(prop) => self.visit_prop(prop),
        }
    }

    fn visit_prop(&mut self, node: &jsc_ast::swc::ast::Prop) {
        match node {
            jsc_ast::swc::ast::Prop::KeyValue(key_value_prop) => {
                self.visit_key_value_prop(key_value_prop)
            }
            jsc_ast::swc::ast::Prop::Shorthand(_) => {}
            _ => {}
        }
    }

    fn visit_key_value_prop(&mut self, node: &jsc_ast::swc::ast::KeyValueProp) {
        let key_symbol = match &node.key {
            jsc_ast::swc::ast::PropName::Ident(key) => {
                Some(self.symbol_table.declare_property(&key.sym, key.span))
            }
            _ => None,
        };

        match &*node.value {
            jsc_ast::swc::ast::Expr::Object(obj_lit) => {
                self.visit_object_lit_with_owner(obj_lit, key_symbol)
            }
            jsc_ast::swc::ast::Expr::Fn(fn_expr) => {
                if let Some(symbol) = key_symbol {
                    self.symbol_table
                        .set_symbol_kind(symbol, SymbolKind::ValueFunction);
                }
                self.visit_function_scope(&fn_expr.function, false);
            }
            _ => self.visit_expr(&node.value),
        }
    }

    fn visit_ident_name(&mut self, node: &jsc_ast::swc::ast::IdentName) {
        self.symbol_table.declare_property(&node.sym, node.span);
    }

    fn visit_call_expr(&mut self, node: &CallExpr) {
        match &node.callee {
            jsc_ast::swc::ast::Callee::Expr(expr) => match *expr.clone() {
                jsc_ast::swc::ast::Expr::Ident(ident) => {
                    let _ = self.symbol_table.add_reference(ident.sym.to_string());
                }
                jsc_ast::swc::ast::Expr::Member(member_expr) => {
                    self.visit_member_expr(&member_expr);
                }
                jsc_ast::swc::ast::Expr::Call(_expr) => {}
                _ => {}
            },
            jsc_ast::swc::ast::Callee::Super(_) => {}
            _ => {}
        }
        for arg in &node.args {
            self.visit_expr_or_spread(arg);
        }
    }

    fn visit_expr_or_spread(&mut self, node: &jsc_ast::swc::ast::ExprOrSpread) {
        self.visit_expr(&node.expr);
    }

    fn visit_ident(&mut self, node: &jsc_ast::swc::ast::Ident) {
        if GLOBAL_IDENTS.contains(&&*node.sym) {
            return;
        }
        if self
            .symbol_table
            .add_reference(node.sym.to_string())
            .is_err()
        {
            self.error(node.span, &format!("Symbol \"{}\" not found", node.sym));
        }
    }

    fn visit_decl(&mut self, node: &jsc_ast::swc::ast::Decl) {
        match node {
            jsc_ast::swc::ast::Decl::Var(var_decl) => self.visit_var_decl(var_decl),
            jsc_ast::swc::ast::Decl::Fn(fn_decl) => self.visit_fn_decl(fn_decl),
            _ => {}
        }
    }
    fn visit_fn_decl(&mut self, node: &jsc_ast::swc::ast::FnDecl) {
        self.symbol_table
            .declare_ident(&node.ident, SymbolKind::ValueFunction);
        self.visit_function_scope(&node.function, node.declare);
    }

    /// Right now all the functions lower to plain function calls
    fn visit_this_expr(&mut self, node: &jsc_ast::swc::ast::ThisExpr) {
        self.error(node.span, "`this` is not supported");
    }

    fn visit_function_body(&mut self, node: &jsc_ast::swc::ast::FunctionBody) {
        self.visit_stmts(&node.stmts);
    }

    fn visit_var_decl(&mut self, node: &jsc_ast::swc::ast::VarDecl) {
        for declaration in &node.decls {
            let owner = declaration.name.as_ident().map(|name| {
                self.symbol_table
                    .declare_ident(&name.id, SymbolKind::ValueVar)
            });

            if let Some(expr) = &declaration.init {
                match &**expr {
                    jsc_ast::swc::ast::Expr::Object(obj_lit) => {
                        self.visit_object_lit_with_owner(obj_lit, owner)
                    }
                    _ => self.visit_expr(expr),
                }
            }
        }
    }

    fn visit_var_declarator(&mut self, node: &jsc_ast::swc::ast::VarDeclarator) {
        if let Some(name) = node.name.as_ident() {
            self.symbol_table
                .declare_ident(&name.id, SymbolKind::ValueVar);
        }
    }
}
