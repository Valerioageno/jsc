use std::collections::{HashMap, HashSet};
use std::env;

use jsc_ast::parser::{ParseError, Parser};
use jsc_ast::swc::ast::{Module as AstModule, ModuleDecl, ModuleItem};
use jsc_ast::swc::common::{GLOBALS, Globals};
use jsc_ast::swc::common::{SourceMap, errors::Handler, hygiene::Mark, sync::Lrc};
use jsc_ast::swc::transform_base::resolver;
use jsc_ast::swc::visit::VisitMutWith;

const PRELUDE_MODULES: [(&str, &str); 3] = [
    (
        "jsc://console",
        include_str!("../std_lib/prelude/console.ts"),
    ),
    (
        "jsc://process",
        include_str!("../std_lib/prelude/process.ts"),
    ),
    ("jsc://Object", include_str!("../std_lib/prelude/object.ts")),
];

/// Represents the id of a module in the source code.
pub type ModuleSpecifier = url::Url;

/// Represents a module in the source code.
/// The source can be either JavaScript or TypeScript
#[derive(Debug, Clone)]
pub struct JsModule {
    id: ModuleSpecifier,
    imports: HashSet<ModuleSpecifier>,
    ast: AstModule,
}

impl JsModule {
    /// Creates a new `JsModule` with the given id and AST.
    pub fn new(id: ModuleSpecifier, ast: AstModule) -> Self {
        JsModule {
            id,
            imports: HashSet::new(),
            ast,
        }
    }

    /// Add an import to the module.
    pub fn add_import(&mut self, id: ModuleSpecifier) -> bool {
        self.imports.insert(id)
    }

    /// Get the module's ast.
    pub fn ast(&self) -> &AstModule {
        &self.ast
    }

    pub fn ast_mut(&mut self) -> &mut AstModule {
        &mut self.ast
    }
}

/// Represents the module variants in the source code.
#[derive(Debug, Clone)]
pub enum Module {
    Js(JsModule),
    // Will add here JSON, WASM, NPM, etc. in the future.
}

#[derive(Debug)]
pub enum ModuleGraphError {
    AstParseError(ParseError),
    UrlParseError(url::ParseError),
}

impl From<ParseError> for ModuleGraphError {
    fn from(value: ParseError) -> Self {
        Self::AstParseError(value)
    }
}

impl From<url::ParseError> for ModuleGraphError {
    fn from(value: url::ParseError) -> Self {
        Self::UrlParseError(value)
    }
}

/// Represents a module graph that contains all modules in the source code.
/// The implementation is based on the `Directed Acyclic Graph (DAG)` data structure.
pub struct ModuleGraph<'a> {
    /// The root path of the source code.
    root: ModuleSpecifier,
    /// All the other files imported in the source code.
    /// This mapping ensures that each module is not parsed multiple times.
    imports: HashMap<ModuleSpecifier, Module>,
    /// The prelude modules that are always imported in the source code.
    /// They include methods like `console.log`, `setTimeout`, etc.
    prelude: Vec<ModuleSpecifier>,
    parser: Parser<'a>,
}

impl<'a> ModuleGraph<'a> {
    /// Creates a new `ModuleGraph` with the given root path.
    pub fn new(
        root: &str,
        source_map: Lrc<SourceMap>,
        handler: &'a Handler,
    ) -> Result<Self, ModuleGraphError> {
        let mut mg = ModuleGraph {
            root: ModuleSpecifier::parse(root)?,
            imports: HashMap::new(),
            prelude: Vec::new(),
            parser: Parser::new(source_map.clone(), handler),
        };

        mg.build()?;
        mg.add_prelude_modules()?;

        let globals = Globals::new();

        mg.resolve_all_modules(&globals);

        Ok(mg)
    }

    /// Mark every module so that context is different preventing
    /// allowing the SymbolTable to rely on the `Ident::to_id` to
    /// find a symbol in the program.
    ///
    /// Otherwise two `const x = 10` defined in two different modules
    /// would be indistinguishable
    fn resolve_all_modules(&mut self, globals: &Globals) {
        GLOBALS.set(globals, || {
            for module in self.imports.values_mut() {
                let Module::Js(js_module) = module;
                let unresolved_mark = Mark::new();
                let top_level_mark = Mark::new();
                js_module.ast_mut().visit_mut_with(&mut resolver(
                    unresolved_mark,
                    top_level_mark,
                    true,
                ));
            }
        })
    }

    fn build(&mut self) -> Result<(), ModuleGraphError> {
        Self::build_recursive(self, self.root.clone())
    }

    fn add_prelude_modules(&mut self) -> Result<(), ModuleGraphError> {
        for (id, source) in PRELUDE_MODULES.iter() {
            let module_id = ModuleSpecifier::parse(id)?;
            let ast = self.parser.parse_module_with_source(id, source)?;
            self.add_import(module_id.clone(), ast);
            self.prelude.push(module_id);
        }
        Ok(())
    }

    fn parse_module(&self, id: &str) -> Result<AstModule, ParseError> {
        self.parser.parse_module(id)
    }

    fn build_recursive(graph: &mut Self, id: ModuleSpecifier) -> Result<(), ModuleGraphError> {
        let module = graph.parse_module(id.path())?;

        graph.add_import(id.clone(), module);

        let saved_mod = graph
            .get_module_mut(&id)
            // Safely unwrap since just added
            .unwrap();

        let Module::Js(module) = saved_mod;

        // Collect all the module's imports
        let imports: Vec<ModuleSpecifier> = module
            .ast
            .body
            .iter()
            .filter_map(|stmt| {
                if let ModuleItem::ModuleDecl(ModuleDecl::Import(import)) = stmt {
                    // TODO: Handle packages imports
                    let absolute_path = env::current_dir()
                        .expect("Failed to get current directory")
                        .join(import.src.value.to_string_lossy().to_string());

                    // TODO: handle typescript imports
                    let url_string = format!("file://{}.js", absolute_path.to_string_lossy());
                    ModuleSpecifier::parse(&url_string).ok()
                } else {
                    None
                }
            })
            .collect();

        for import_id in imports {
            let saved_mod = graph.get_module_mut(&id).unwrap();

            let Module::Js(module) = saved_mod;
            module.add_import(import_id.clone());

            Self::build_recursive(graph, import_id.clone())?;
        }
        Ok(())
    }

    pub fn jsc_program(&mut self) -> jsc_ast::Program {
        let sorted = self.sort();

        let modules = sorted
            .iter()
            .map(|(name, m)| match m {
                Module::Js(module) => (name.to_owned(), module.ast().clone()),
            })
            .collect::<Vec<(String, jsc_ast::swc::ast::Module)>>();

        jsc_ast::Program::new(modules)
    }

    /// Add import module to the module graph
    fn add_import(&mut self, id: ModuleSpecifier, ast: AstModule) {
        let module = JsModule::new(id.clone(), ast);
        // Silentry ignore already parsed modules
        _ = self.imports.insert(id.clone(), Module::Js(module));
    }

    fn get_module_mut(&mut self, id: &ModuleSpecifier) -> Option<&mut Module> {
        self.imports.get_mut(id)
    }

    /// Performs a topological sort of the modules in the graph,
    /// starting from the leaf nodes and progressing towards the root module.
    pub fn sort(&self) -> Vec<(String, Module)> {
        let mut sorted = Vec::new();
        let mut visited = HashSet::new();

        fn visit(
            module: &Module,
            graph: &ModuleGraph,
            visited: &mut HashSet<ModuleSpecifier>,
            sorted: &mut Vec<(String, Module)>,
        ) {
            match module {
                Module::Js(js_module) => {
                    if visited.insert(js_module.id.clone()) {
                        for import in &js_module.imports {
                            if let Some(imported_module) = graph.imports.get(import) {
                                visit(imported_module, graph, visited, sorted);
                            }
                        }
                        // Internal module
                        if js_module.id.scheme() == "jsc" {
                            sorted.push((
                                js_module
                                    .id
                                    .domain()
                                    // Safe unwrap since we control the scheme
                                    .unwrap()
                                    .to_string(),
                                module.clone(),
                            ));
                        } else {
                            sorted.push((js_module.id.path().to_string(), module.clone()));
                        }
                    }
                }
            }
        }

        for prelude_id in &self.prelude {
            if let Some(prelude_module) = self.imports.get(prelude_id) {
                visit(prelude_module, self, &mut visited, &mut sorted);
            }
        }

        if let Some(root_module) = self.imports.get(&self.root) {
            visit(root_module, self, &mut visited, &mut sorted);
        }

        sorted
    }
}
