use crate::cli::{CodegenArgs, CodegenPipeline, CompileArgs};
use jsc_ast::swc::common::errors::Handler;
use jsc_ast::swc::common::{SourceMap, sync::Lrc};
use jsc_ast::visit::AstVisitor;
use jsc_graph::{ModuleGraph, ModuleGraphError};
use jsc_ir::IrBuilder;
use jsc_llvm_codegen::codegen::CodeGen;
use jsc_llvm_codegen::memory_buffer::MemoryBuffer;
use jsc_llvm_codegen::module::Module;
use jsc_llvm_codegen::target_machine::{TargetMachine, init_targets};
use jsc_llvm_codegen::{IrCodegen, ModuleCodegenCompileErr};
use jsc_static_analyzer::{StaticAnalysisArtifacts, StaticAnalysisError, StaticAnalyzer};
use std::fmt;
use std::path::PathBuf;

const RUNTIME_OBJ_FILE: &[u8] = include_bytes!("../jsc_runtime.a");
const RUST_RUNTIME_LIBS_PATH: &str = "/root/.rustup/toolchains/1.89-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-musl/lib/self-contained";

pub enum CompilationError {
    MissingSource,
    FailedToGenerateFile,
    FailedToCreateDistFolder,
    FailedToCreateRuntimeFile,
    FaieldToLink,
    FailedToBuildModuleGraph,
    FailedStaticAnalysis,
    FailedToGenerateLLVMIR,
}

impl From<ModuleCodegenCompileErr> for CompilationError {
    fn from(_: ModuleCodegenCompileErr) -> Self {
        CompilationError::FailedToGenerateLLVMIR
    }
}

impl From<ModuleGraphError> for CompilationError {
    fn from(_: ModuleGraphError) -> Self {
        CompilationError::FailedToBuildModuleGraph
    }
}

impl From<StaticAnalysisError> for CompilationError {
    fn from(_: StaticAnalysisError) -> Self {
        CompilationError::FailedStaticAnalysis
    }
}

impl CompilationError {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FailedToCreateRuntimeFile => "Failed to create runtime",
            Self::FailedToBuildModuleGraph => "Failed to build module graph",
            Self::MissingSource => "Missing source",
            Self::FailedToCreateDistFolder => "Failed to create dist folder",
            Self::FailedToGenerateFile => "Failed to generate file",
            Self::FaieldToLink => "Failed to link object files",
            Self::FailedStaticAnalysis => "Failed static analysis",
            Self::FailedToGenerateLLVMIR => "Failed to generate LLVM IR",
        }
    }
}

impl fmt::Debug for CompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

pub struct Compiler {
    /// The output folder where the compiled files will be placed
    output_folder: PathBuf,
    /// The name of the executable to be generated (within the output folder)
    executable_name: String,
    /// The path representing the source code of the entry point file
    /// Modules will be resolved by the compiler
    source: String,
    /// The codegen related options
    codegen: CodegenArgs,
    /// Print debug info
    debug: bool,
}

impl Compiler {
    /// Create a new Compiler struct
    pub fn new(config: &CompileArgs) -> Self {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            eprintln!("Failed to get current directory");
            std::process::exit(1);
        });

        let output_path = current_dir.join(PathBuf::from(&config.output));

        let output_folder = output_path
            .parent()
            .unwrap_or_else(|| {
                eprintln!("Failed to get output folder");
                std::process::exit(1);
            })
            .to_owned();

        let executable_name = output_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("app")
            .to_string();

        let source = format!(
            "file://{}",
            current_dir
                .join(PathBuf::from(&config.input))
                .to_string_lossy()
        );

        Self {
            output_folder,
            executable_name,
            source,
            codegen: config.codegen.clone(),
            debug: config.debug,
        }
    }

    pub fn new_ephemeral(input: &str, codegen: CodegenArgs, output_folder: PathBuf) -> Self {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            eprintln!("Failed to get current directory");
            std::process::exit(1);
        });

        let source = format!(
            "file://{}",
            current_dir.join(PathBuf::from(input)).to_string_lossy()
        );

        Self {
            output_folder,
            executable_name: "app".to_string(),
            source,
            codegen,
            debug: false,
        }
    }

    pub fn executable_path(&self) -> PathBuf {
        self.output_folder.join(&self.executable_name)
    }

    pub fn compile(&self) -> Result<(), CompilationError> {
        if self.source.is_empty() {
            return Err(CompilationError::MissingSource);
        }

        let source_map: Lrc<SourceMap> = Default::default();
        let handler = Handler::with_tty_emitter(
            jsc_ast::swc::common::errors::ColorConfig::Auto,
            true,
            false,
            Some(source_map.clone()),
        );

        let program = ModuleGraph::new(&self.source, source_map.clone(), &handler)?.jsc_program();

        match self.codegen.pipeline {
            CodegenPipeline::V1 => {
                init_targets();
                let llvm_module = Module::new();
                let mut codegen = CodeGen::new(&llvm_module);

                codegen.visit_program(&program);
                codegen.dump_module();

                let mut buffer = MemoryBuffer::default();
                let target_machine = TargetMachine::new(
                    c"x86_64-unknown-linux-musl".into(),
                    c"raptorlake".into(),
                    c"".into(),
                );

                codegen.run_optimization_passes(&target_machine, self.codegen.opt_level.into());

                codegen.compile_to_obj(&mut buffer, target_machine);

                if !self.output_folder.exists()
                    && let Err(_e) = std::fs::create_dir(&self.output_folder)
                {
                    return Err(CompilationError::FailedToCreateDistFolder);
                }

                self.generate_runtime_source()?;

                let tmp_dir = self.output_folder.join("tmp");

                if let Err(_e) = std::fs::write(tmp_dir.join("program.o"), buffer.bytes()) {
                    return Err(CompilationError::FailedToGenerateFile);
                }

                let out_file = self.output_folder.join(&self.executable_name);

                if jsc_linker::link_elf(vec![
                    "ld.lld",
                    "-static",
                    "-nostdlib",
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crt1.o"),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crti.o"),
                    &tmp_dir.join("runtime.a").to_string_lossy(),
                    &tmp_dir.join("program.o").to_string_lossy(),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crtn.o"),
                    // TODO: Let JSC load the correct lib archives
                    &format!("{RUST_RUNTIME_LIBS_PATH}/libc.a"),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/libunwind.a"),
                    "/usr/lib/gcc/x86_64-linux-gnu/12/libgcc.a",
                    "-o",
                    &out_file.to_string_lossy(),
                ])
                .is_err()
                {
                    return Err(CompilationError::FaieldToLink);
                };
            }
            CodegenPipeline::V2 => {
                let StaticAnalysisArtifacts { symbol_table } =
                    StaticAnalyzer::new(&program, source_map.clone(), &handler).analyze()?;

                if self.debug {
                    let _ = &symbol_table.dump();
                }

                let ir = IrBuilder::new(&program, &symbol_table).build();

                if self.debug {
                    println!("{ir}")
                }

                let mut llvm_codegen = IrCodegen::new(&ir);

                init_targets();

                llvm_codegen.compile()?;

                let mut buffer = MemoryBuffer::default();
                let target_machine = TargetMachine::new(
                    c"x86_64-unknown-linux-musl".into(),
                    c"raptorlake".into(),
                    c"".into(),
                );

                llvm_codegen
                    .run_optimization_passes(&target_machine, self.codegen.opt_level.into());

                if self.debug {
                    llvm_codegen.dump();
                }

                llvm_codegen.compile_to_obj(&mut buffer, target_machine);

                if !self.output_folder.exists()
                    && let Err(_e) = std::fs::create_dir(&self.output_folder)
                {
                    return Err(CompilationError::FailedToCreateDistFolder);
                }

                self.generate_runtime_source()?;

                let tmp_dir = self.output_folder.join("tmp");

                if let Err(_e) = std::fs::write(tmp_dir.join("program.o"), buffer.bytes()) {
                    return Err(CompilationError::FailedToGenerateFile);
                }

                let out_file = self.output_folder.join(&self.executable_name);

                if jsc_linker::link_elf(vec![
                    "ld.lld",
                    "-static",
                    "-nostdlib",
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crt1.o"),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crti.o"),
                    &tmp_dir.join("runtime.a").to_string_lossy(),
                    &tmp_dir.join("program.o").to_string_lossy(),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/crtn.o"),
                    // TODO: Let JSC load the correct lib archives
                    &format!("{RUST_RUNTIME_LIBS_PATH}/libc.a"),
                    &format!("{RUST_RUNTIME_LIBS_PATH}/libunwind.a"),
                    "/usr/lib/gcc/x86_64-linux-gnu/12/libgcc.a",
                    "-o",
                    &out_file.to_string_lossy(),
                ])
                .is_err()
                {
                    return Err(CompilationError::FaieldToLink);
                };
            }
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
        const RUNTIME_FILE: &str = "runtime.a";

        let tmp_dir = self.output_folder.join("tmp");

        if !tmp_dir.exists()
            && let Err(_e) = std::fs::create_dir(&tmp_dir)
        {
            return Err(CompilationError::FailedToCreateDistFolder);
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
