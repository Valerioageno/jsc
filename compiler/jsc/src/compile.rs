use jsc_llvm::codegen::CodeGen;
use jsc_llvm::memory_buffer::MemoryBuffer;
use jsc_llvm::module::Module;
use jsc_llvm::target_machine::{TargetMachine, init_targets};
use jsc_parser::{Parser, error::Error};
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
    FailedAstGeneration(Error),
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
            Self::FailedAstGeneration(error) => {
                write!(f, "{error}")
            }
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

        init_targets();

        let mut parser = Parser::new(self.source);
        match parser.parse_module() {
            Ok(ast) => {
                dbg!(&ast);
                let llvm_module = Module::new();
                let codegen = CodeGen::new(&llvm_module);
                _ = ast.visit(&codegen);

                println!("{}", codegen.print_module());

                let mut buffer = MemoryBuffer::default();
                let target_machine = TargetMachine::default();

                codegen.compile_to_obj(&mut buffer, target_machine);

                if !self.config.folder_name.exists() {
                    if let Err(_e) = std::fs::create_dir(&self.config.folder_name) {
                        return Err(CompilationError::FailedToCreateDistFolder);
                    }
                }

                self.generate_runtime_source()?;

                let tmp_dir = self.config.folder_name.join("tmp");

                if let Err(_e) = std::fs::write(tmp_dir.join("program.o"), buffer.bytes()) {
                    return Err(CompilationError::FailedToGenerateFile);
                }
                let out_file = self.config.folder_name.join(self.config.executable_name);

                _ = jsc_linker::link_elf(vec![
                    "ld.lld",
                    &tmp_dir.join("runtime.o").to_string_lossy(),
                    &tmp_dir.join("program.o").to_string_lossy(),
                    "-o",
                    &out_file.to_string_lossy(),
                ]);
            }
            Err(error) => return Err(CompilationError::FailedAstGeneration(error)),
        }

        Ok(())
    }

    /// Inefficient solution !!!!
    /// This function generates the runtime object file inside `dist/tmp`
    /// so that LLD can be called with it among the CLI arguments
    ///
    /// TODO: Create an LLD binding that allows passing the object
    /// file as buffer
    fn generate_runtime_source(&self) -> Result<(), CompilationError> {
        const RUNTIME_FILE: &str = "runtime.o";

        let tmp_dir = self.config.folder_name.join("tmp");

        if !tmp_dir.exists() {
            if let Err(_e) = std::fs::create_dir(&tmp_dir) {
                return Err(CompilationError::FailedToCreateDistFolder);
            }
        }

        let runtime_file = tmp_dir.join(RUNTIME_FILE);

        // Just create the runtime.o file in dist/tmp
        if let Err(e) = std::fs::write(&runtime_file, RUNTIME_OBJ_FILE) {
            println!("{e}");
            return Err(CompilationError::FailedToCreateRuntimeFile);
        }

        Ok(())
    }
}

impl Default for Compiler<'_> {
    fn default() -> Self {
        Compiler::new(Config::default())
    }
}
