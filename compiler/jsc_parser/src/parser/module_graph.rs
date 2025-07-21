use std::collections::HashMap;

struct ModuleId(String);

struct Module {
    pub name: String,
}

/// The ModuleGraph is an acyclic graph that represents the modules in the program.
pub struct ModuleGraph {
    nodes: HashMap<ModuleId, Module>,
    edges: Vec<(ModuleId, ModuleId)>,
}

impl ModuleGraph {
    pub fn new() -> Self {
        ModuleGraph {
            nodes: HashMap::new(),
            edges: Vec::new(),
        }
    }

    pub fn sort(&self) -> Vec<ModuleId> {
        todo!("Implement topological sort to resolve dependencies")
    }
}
