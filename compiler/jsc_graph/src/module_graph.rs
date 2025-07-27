use std::collections::{HashMap, HashSet};
use std::env;

use jsc_ast::parser::parse_module;
use jsc_ast::swc::ast::{Module as AstModule, ModuleDecl, ModuleItem};

/// Represents the id of a module in the source code.
pub type ModuleSpecifier = url::Url;

/// Represents a module in the source code.
/// The source can be either JavaScript or TypeScript
#[derive(Debug)]
struct JsModule {
    id: ModuleSpecifier,
    imports: HashSet<ModuleSpecifier>,
    ast: AstModule,
}

impl JsModule {
    pub fn new(id: ModuleSpecifier, ast: AstModule) -> Self {
        JsModule {
            id,
            imports: HashSet::new(),
            ast,
        }
    }

    pub fn add_import(&mut self, id: ModuleSpecifier) -> bool {
        self.imports.insert(id)
    }
}

/// Represents the module variants in the source code.
#[derive(Debug)]
enum Module {
    Js(JsModule),
    // Will add here JSON, WASM, NPM, etc. in the future.
}

/// Represents a module graph that contains all modules in the source code.
/// The implementation is based on the `Directed Acyclic Graph (DAG)` data structure.
#[derive(Debug)]
pub struct ModuleGraph {
    /// The root path of the source code.
    root: ModuleSpecifier,
    /// All the other files imported in the source code.
    /// This mapping ensures that each module is not parsed multiple times.
    imports: HashMap<ModuleSpecifier, Module>,
}

#[derive(Debug)]
pub enum BuildError {
    FailedImportParse,
}

impl ModuleGraph {
    /// Creates a new `ModuleGraph` with the given root path.
    pub fn new<'a>(root: &'a str) -> Result<Self, url::ParseError> {
        Ok(ModuleGraph {
            root: ModuleSpecifier::parse(root)?,
            imports: HashMap::new(),
        })
    }

    /// Iterates over the project nodes and builds the module graph.
    pub fn build(&mut self) -> Result<(), BuildError> {
        Self::build_recursive(self, self.root.clone())
    }

    fn build_recursive(graph: &mut Self, id: ModuleSpecifier) -> Result<(), BuildError> {
        let module = parse_module(&id.path());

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
                        .join(import.src.value.as_str());

                    // TODO: handle typescript imports
                    let url_string = format!("file://{}.js", absolute_path.to_string_lossy());
                    ModuleSpecifier::parse(&url_string).ok()
                } else {
                    None
                }
            })
            .collect();

        // Process imports after collecting them
        for import_id in imports {
            let saved_mod = graph
                .get_module_mut(&id)
                // Safely unwrap since just added
                .unwrap();

            if let Module::Js(module) = saved_mod {
                module.add_import(import_id.clone());
            }

            Self::build_recursive(graph, import_id.clone())?;
        }

        Ok(())
    }

    /// Add import module to the module graph
    fn add_import(&mut self, id: ModuleSpecifier, ast: AstModule) {
        let module = JsModule::new(id.clone(), ast);
        // Silentry ignore already parsed modules
        _ = self.imports.insert(id.clone(), Module::Js(module));
    }

    fn get_module_mut<'a>(&mut self, id: &'a ModuleSpecifier) -> Option<&mut Module> {
        self.imports.get_mut(id)
    }

    // TODO: Check if the analyhsis logic is already implemented in the `swc` crate.
    pub fn analyze(&self) -> ! {
        // Analyze the module graph to find unused modules, circular dependencies, etc.
        todo!("Implement the analysis logic for the module graph");
    }

    /// Topologically sorts the modules in the graph.
    pub fn sort(&self) -> ! {
        todo!("Implement the sorting logic for the module graph");
    }
}
