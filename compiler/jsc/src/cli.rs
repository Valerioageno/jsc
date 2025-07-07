use crate::commands::{compile_source, run_repl};
use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
enum Command {
    /// Run the REPL (Read-Eval-Print Loop)
    Repl {
        output: Option<String>,
        #[arg(short, long)]
        emit: Option<bool>,
    },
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
        Command::Repl { output, emit } => {
            run_repl(output.unwrap_or_default().into(), emit.unwrap_or(false));
        }
        Command::CompileSource { source } => {
            compile_source(source);
        }
    }

    std::process::exit(0);
}
