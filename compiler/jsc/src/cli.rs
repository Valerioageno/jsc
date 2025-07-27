use crate::commands::compile_source;
use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
enum Command {
    /// Compile the given file to executable
    CompileSource { source: Option<String> },
}

#[derive(Parser, Debug)]
#[command(version, about = "The Javascript compiler")]
struct Cli {
    #[command(subcommand)]
    commands: Option<Command>,
}

pub fn run_cli() {
    let Cli { commands } = Cli::parse();

    let commands = commands.unwrap_or(Command::CompileSource { source: None });

    match commands {
        Command::CompileSource { source } => {
            compile_source(source);
        }
    }

    std::process::exit(0);
}
