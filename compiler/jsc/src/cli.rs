use crate::compile::Compiler;
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::process;

#[derive(Subcommand, Debug)]
enum Command {
    /// Compile the given source to executable (default command)
    Compile(CompileArgs),
    /// Compile the given source and immediately execute it
    Run(CompileArgs),
    /// Compile and immediately execute the given source without emitting any
    /// file to the current working directory (build artifacts are placed in
    /// a temporary directory that is removed right after execution).
    /// The `--output`/`-o` flag is ignored.
    Flash(CompileArgs),
}

#[derive(Parser, Debug)]
#[command(version, about = "The JavaScript Compiler", long_about = None)]
struct Cli {
    #[clap(flatten)]
    compile_args: CompileArgs,
    #[clap(subcommand)]
    command: Option<Command>,
}

/// Represents the optimization levels for code generation
#[derive(Default, Debug, Copy, Clone, ValueEnum)]
pub enum OptLevel {
    /// Optimization level 1 (less aggressive)
    #[default]
    O1,
    /// Optimization level 2 (mid)
    O2,
    /// Optimization level 3 (most aggressive)
    O3,
}

impl TryFrom<&str> for OptLevel {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "O1" => Ok(OptLevel::O1),
            "O2" => Ok(OptLevel::O2),
            "O3" => Ok(OptLevel::O3),
            _ => Err(format!("Invalid optimization level: {value}")),
        }
    }
}

impl From<OptLevel> for String {
    fn from(opt_level: OptLevel) -> Self {
        match opt_level {
            OptLevel::O1 => "O1".to_string(),
            OptLevel::O2 => "O2".to_string(),
            OptLevel::O3 => "O3".to_string(),
        }
    }
}

/// Picks the codegen pipeline
#[derive(Default, Debug, Copy, Clone, ValueEnum)]
pub enum CodegenPipeline {
    /// AST -> Analysis -> IR -> LLVM IR -> exe
    #[default]
    V1,
    /// Empty
    V2,
}

impl TryFrom<&str> for CodegenPipeline {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "V1" => Ok(CodegenPipeline::V1),
            _ => Err(format!("Invalid pipeline: {value}")),
        }
    }
}

impl From<CodegenPipeline> for String {
    fn from(pipeline: CodegenPipeline) -> Self {
        match pipeline {
            CodegenPipeline::V1 => "V1".to_string(),
            CodegenPipeline::V2 => "V2".to_string(),
        }
    }
}

#[derive(Debug, Args, Clone, Default)]
pub struct CodegenArgs {
    /// Set the optimization level for code generation (O1, O2, O3).
    pub opt_level: OptLevel,
    /// Set the used compilation pipeline. Used for test different compilation pipelines during
    /// development
    pub pipeline: CodegenPipeline,
}

#[derive(Args, Debug)]
pub struct CompileArgs {
    /// The input file to compile (default: index.ts)
    #[arg(short, long, default_value = "index.ts")]
    pub input: String,

    /// The executable output folder path (default: ./dist/app)
    #[arg(short, long, default_value = "./dist/app")]
    pub output: String,

    /// Configure the codegen options
    #[arg(short = 'C', long = "codegen", value_parser = parse_codegen_option, default_value = "opt-level=O1")]
    pub codegen: CodegenArgs,

    /// Print IR results on std output
    #[arg(short = 'D', long)]
    pub debug: bool,
    /// Disable static analyzer warnings
    #[arg(long)]
    pub no_warnings: bool,
}

/// Custom parser for `-C` options
fn parse_codegen_option(s: &str) -> Result<CodegenArgs, String> {
    let mut args = CodegenArgs::default();

    for part in s.split(',') {
        let (key, value) = part
            .split_once('=')
            .ok_or("Expected format: -C opt-level=<value>,pipeline=<value>")?;

        match key {
            "opt-level" => args.opt_level = OptLevel::try_from(value)?,
            "pipeline" => args.pipeline = CodegenPipeline::try_from(value)?,
            _ => return Err(format!("Unknown codegen option: {key}")),
        }
    }

    Ok(args)
}

/// Compile the given file using the provided configuration
fn compile(config: &CompileArgs) {
    let compiler = Compiler::new(config);

    if let Err(err) = compiler.compile() {
        eprintln!("{err:?}");
        process::exit(1);
    }
}

/// Compile and immediately execute the given source, keeping every build
/// artifact inside a temporary directory that is removed right after the
/// compiled executable finishes running.
fn flash(config: &CompileArgs) {
    let tmp_dir = tempfile::tempdir().unwrap_or_else(|_| {
        eprintln!("Failed to create temporary directory");
        process::exit(1);
    });

    let compiler = Compiler::new_ephemeral(
        &config.input,
        config.codegen.clone(),
        tmp_dir.path().to_owned(),
    );

    if let Err(err) = compiler.compile() {
        eprintln!("{err:?}");
        drop(tmp_dir);
        process::exit(1);
    }

    let status = process::Command::new(compiler.executable_path())
        .stdout(process::Stdio::inherit())
        .stderr(process::Stdio::inherit())
        .status()
        .expect("Failed to execute compiled program");

    // `std::process::exit` does not run destructors, so the temporary
    // directory must be dropped (and therefore deleted) explicitly first.
    drop(tmp_dir);

    process::exit(status.code().unwrap_or(1));
}

// Run the CLI application
pub fn run_cli() {
    let cli = Cli::parse();

    match &cli.command {
        None => {
            compile(&cli.compile_args);
        }
        Some(command) => match command {
            Command::Compile(args) => compile(args),
            Command::Run(args) => {
                compile(args);
                let output = process::Command::new(&args.output)
                    .stdout(process::Stdio::inherit())
                    .stderr(process::Stdio::inherit())
                    .output()
                    .expect("Failed to execute compiled program");

                if !output.status.success() {
                    eprintln!("Subprocess failed with status: {}", output.status);
                    process::exit(1);
                }
            }
            Command::Flash(args) => flash(args),
        },
    }
}
