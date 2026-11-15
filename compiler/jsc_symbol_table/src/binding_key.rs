use jsc_ast::swc::ast::{BindingIdent, Ident};

/// This struct is meant to allow future usage of the SymbolTable for different Tree structures than
/// the JS AST.
///
/// Note: The SymbolTable itself is currently not generic enough.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BindingKey {
    name: String,
    context: u32,
}

impl From<&Ident> for BindingKey {
    fn from(ident: &Ident) -> Self {
        let (name, context) = ident.to_id();

        Self {
            name: name.to_string(),
            context: context.as_u32(),
        }
    }
}

impl From<&BindingIdent> for BindingKey {
    fn from(binding: &BindingIdent) -> Self {
        (&binding.id).into()
    }
}
