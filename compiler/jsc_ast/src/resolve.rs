use swc_common::{GLOBALS, Globals, hygiene::Mark};
use swc_ecma_ast::Module;
use swc_ecma_transforms_base::resolver;
use swc_ecma_visit::VisitMutWith;

/// Resolve all the identifiers of each ES module, adding a unique context for each.
///
/// This prevents identifiers clash across ES modules
pub fn resolve_modules<'a>(modules: impl IntoIterator<Item = &'a mut Module>) {
    let globals = Globals::new();

    GLOBALS.set(&globals, || {
        for module in modules {
            let unresolved_mark = Mark::new();
            let top_level_mark = Mark::new();
            module.visit_mut_with(&mut resolver(unresolved_mark, top_level_mark, true));
        }
    });
}
