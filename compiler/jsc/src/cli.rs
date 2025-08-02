use crate::commands::compile_source;
use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about = "The JavaScript compiler", long_about = None)]
struct Cli {
    #[clap(flatten)]
    compile_args: CompileArgs,
    #[clap(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Compile the given file to executable
    Compile(CompileArgs),
}

#[derive(Args, Debug)]
struct CompileArgs {
    #[arg(short, long)]
    input: Option<String>,
}

pub fn run_cli() {
    let cli = Cli::parse();

    match &cli.command {
        None => {
            // Default: treat as compile if -i/--input is passed at the top level
            if let Some(input) = &cli.compile_args.input {
                compile_source(Some(input.clone()));
            } else {
                compile_source(Some("index.ts".to_string()));
            }
        }
        Some(Command::Compile(args)) => {
            compile_source(args.input.clone());
        }
    }
}
