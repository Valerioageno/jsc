use jsc_graph::ModuleGraph;
use std::path::PathBuf;
use std::{env, fmt};

const RUNTIME_OBJ_FILE: &[u8] = include_bytes!("../jsc_runtime.o");

/// Configure the compilation output
pub struct Config<'a> {
    folder_name: PathBuf,
    executable_name: &'a str,
}

impl Default for Config<'_> {
    fn default() -> Self {
        match env::current_dir() {
            Ok(current_dir) => Config {
                folder_name: current_dir.join("dist"),
                executable_name: "app",
            },
            Err(_e) => {
                eprint!("Failed to read the current directory");
                Config {
                    folder_name: PathBuf::from("dist"),
                    executable_name: "app",
                }
            }
        }
    }
}

pub enum CompilationError {
    MissingSource,
    FailedAstGeneration,
    FailedToGenerateFile,
    FailedToCreateDistFolder,
    FailedToCreateRuntimeFile,
}

impl CompilationError {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FailedToCreateRuntimeFile => "Failed to create runtime",
            Self::MissingSource => "Missing source",
            Self::FailedToCreateDistFolder => "Failed to create dist folder",
            Self::FailedToGenerateFile => "Failed to generate file",
            _ => "Unknown error",
        }
    }
}

impl fmt::Debug for CompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            _ => write!(f, "{}", self.as_str()),
        }
    }
}

pub struct Compiler<'a> {
    config: Config<'a>,
    /// The string representing the source code of the entry point file
    /// Modules will be resolved by the compiler
    source: &'a str,
}

impl<'a> Compiler<'a> {
    /// Create a new Compiler struct
    pub fn new(config: Config<'a>) -> Self {
        Self { config, source: "" }
    }

    pub fn set_source(&mut self, source: &'a str) {
        self.source = source;
    }

    pub fn compile(&self) -> Result<(), CompilationError> {
        if self.source.is_empty() {
            return Err(CompilationError::MissingSource);
        }

        let mut module_graph =
            ModuleGraph::new(self.source).expect("Failed to create module graph");

        module_graph.build().unwrap();
        module_graph.add_prelude_modules();

        let sorted = module_graph.sort();

        dbg!(&sorted);

        //init_targets();

        Ok(())
    }

    /// Inefficient solution !!!!
    /// This function generates the runtime object file inside `dist/tmp`
    /// so that LLD can be called with it among the CLI arguments
    ///
    /// TODO: Create an LLD binding that allows passing the object
    /// file as buffer
    fn generate_runtime_source(&self) -> Result<(), CompilationError> {
        todo!("Generate the runtime.o file in dist/tmp");
        //const RUNTIME_FILE: &str = "runtime.o";

        //let tmp_dir = self.config.folder_name.join("tmp");

        //if !tmp_dir.exists() {
        //if let Err(_e) = std::fs::create_dir(&tmp_dir) {
        //return Err(CompilationError::FailedToCreateDistFolder);
        //}
        //}

        //let runtime_file = tmp_dir.join(RUNTIME_FILE);

        //// Just create the runtime.o file in dist/tmp
        //if let Err(e) = std::fs::write(&runtime_file, RUNTIME_OBJ_FILE) {
        //println!("{e}");
        //return Err(CompilationError::FailedToCreateRuntimeFile);
        //}

        //Ok(())
    }
}

impl Default for Compiler<'_> {
    fn default() -> Self {
        Compiler::new(Config::default())
    }
}
