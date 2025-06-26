use crate::commands::repl::run_repl;
use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
enum Command {
    /// Run the REPL (Read-Eval-Print Loop)
    Repl {
        output: Option<String>,
        #[arg(short, long)]
        emit: Option<bool>,
    },
}

#[derive(Parser, Debug)]
#[command(version, about = "The Javascript compiler")]
struct Cli {
    #[command(subcommand)]
    commands: Option<Command>,
}

pub fn run_cli() {
    let Cli { commands } = Cli::parse();

    let commands = commands.unwrap_or(Command::Repl {
        output: None,
        emit: Some(true),
    });

    match commands {
        Command::Repl { output, emit } => {
            run_repl(output.unwrap_or_default().into(), emit.unwrap_or(false));
        }
    }

    std::process::exit(0);
}
