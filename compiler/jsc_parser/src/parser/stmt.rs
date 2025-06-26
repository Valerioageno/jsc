use crate::error::Result;
use crate::parser::Parser;
use crate::token::TokenType;
use jsc_common::{Span, Spanned};

use jsc_ast::{Decl, ExprStmt, Stmt, VarDecl, VarDeclKind, VarDeclarator};

impl Parser<'_> {
    /// Parse a statement
    pub fn parse_stmt(&mut self) -> Result<Stmt> {
        match self.current_token_type() {
            TokenType::LBrace => todo!("parse block statement"),
            TokenType::Return => todo!("parse return statement"),
            TokenType::Var => self.parse_var_decl_stmt(VarDeclKind::Var),
            TokenType::Let => self.parse_var_decl_stmt(VarDeclKind::Let),
            TokenType::Const => self.parse_var_decl_stmt(VarDeclKind::Const),
            _ => self.parse_expr_stmt(),
        }
    }

    /// Parse an expression statement
    fn parse_expr_stmt(&mut self) -> Result<Stmt> {
        let expr = self.parse_expr()?;
        let span = expr.span();

        // Consume semicolon if present
        if self.is(TokenType::Semi) {
            self.lexer.next_token()?;
        }

        Ok(Stmt::Expr(ExprStmt { span, expr }))
    }

    /// Parse a variable declaration statement
    fn parse_var_decl_stmt(&mut self, kind: VarDeclKind) -> Result<Stmt> {
        let start_span = self.current_span();
        self.lexer.next_token()?; // Consume 'var', 'let', or 'const'

        let mut decls = Vec::new();

        // Parse variable declarations
        loop {
            let decl = self.parse_var_declarator()?;
            decls.push(decl);

            // Check if there are more declarations
            if self.is(TokenType::Comma) {
                self.lexer.next_token()?; // Consume ','
            } else {
                break;
            }
        }

        // Consume semicolon if present
        if self.is(TokenType::Semi) {
            self.lexer.next_token()?;
        }

        let span = Span::new(start_span.lo, start_span.hi);
        Ok(Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span,
            kind,
            decls,
        }))))
    }

    /// Parse a variable declarator
    fn parse_var_declarator(&mut self) -> Result<VarDeclarator> {
        // Parse the variable name (pattern)
        let name = self.parse_pat()?;
        let span = name.span();

        Ok(VarDeclarator { span, name })
    }
}
