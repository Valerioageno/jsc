use chrono::Utc;
use jsc_llvm::codegen::CodeGen;
use jsc_llvm::module::Module;
use jsc_parser::Parser;
use std::io;
use std::io::Write;
use std::path::PathBuf;

#[macro_export]
/// Log a message in the terminal using the custom REPL formatter.
macro_rules! repl_print {
    ($($arg:tt)*) => {{
        print!(">>> {}", format!($($arg)*));
    }};
}

#[derive(Default, Debug, Clone)]
pub enum ReplOutput {
    Ast,
    #[default]
    LlvmIr,
}

impl From<String> for ReplOutput {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "ast" => ReplOutput::Ast,
            "llvm" | "llvm-ir" => ReplOutput::LlvmIr,
            _ => ReplOutput::default(),
        }
    }
}

pub fn run_repl(output: ReplOutput, emit: bool) {
    println!("Type 'quit' or 'q' to exit the REPL.");
    let mut input = String::new();

    loop {
        input.clear();

        repl_print!("");
        io::stdout().flush().unwrap();

        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Error reading input");
            continue;
        }

        let trimmed_input = input.trim().to_string();
        if trimmed_input.eq_ignore_ascii_case("quit") || trimmed_input.eq_ignore_ascii_case("q") {
            break;
        }

        // Handle multiline input if the line ends with '{'
        // TODO: supports multi-scopes (or objects)
        if trimmed_input.ends_with('{') {
            let mut multiline_input = trimmed_input.clone();
            loop {
                repl_print!("");
                io::stdout().flush().unwrap();
                if io::stdin().read_line(&mut input).is_err() {
                    eprintln!("Error reading input");
                    continue;
                }

                let line = input.trim();
                multiline_input.push('\n');
                multiline_input.push_str(line);

                if line.ends_with('}') {
                    break;
                }
            }
        }

        match output {
            ReplOutput::Ast => {
                repl_print!("AST:\n");
                parse_program_to_ast(&input, emit);
            }
            ReplOutput::LlvmIr => {
                repl_print!("LLVM IR:\n");
                parse_program_to_llvm(&input, emit);
            }
        }
    }
}

/// Emit the output to a file with a timestamped name in the `emit/` folder.
fn emit_file(value: String, output: ReplOutput) {
    if !std::path::Path::new("emit").exists() {
        if let Err(e) = std::fs::create_dir("emit") {
            repl_print!("Error creating emit directory: {}", e);
            return;
        }
    }

    let now = Utc::now().format("%Y-%m-%d_%H:%M:%S").to_string();
    let file_name = match output {
        ReplOutput::Ast => PathBuf::from(format!("emit/{now}.txt")),
        ReplOutput::LlvmIr => PathBuf::from(format!("emit/{now}.ll")),
    };

    if let Err(e) = std::fs::write(&file_name, value) {
        repl_print!(
            "Error writing to file {}: {}",
            file_name.to_string_lossy(),
            e
        );
    } else {
        repl_print!("Output written to: {}\n", file_name.to_string_lossy());
    }
}

/// Parses a program from the input string and print the corresponding AST.
fn parse_program_to_ast(input: &str, emit: bool) {
    let mut parser = Parser::new(input);

    match parser.parse() {
        Ok(ast) => {
            if emit {
                let ast_str = format!("{:#?}", ast);
                emit_file(ast_str, ReplOutput::Ast);
            } else {
                repl_print!("{:#?}\n", ast);
            }
        }

        Err(err) => {
            repl_print!("Error: {:?}", err);
        }
    }
}

/// Parses a program from the input string and print the corresponding LLVM IR.
fn parse_program_to_llvm(input: &str, emit: bool) {
    let mut parser = Parser::new(input);

    match parser.parse() {
        Ok(ast) => {
            let llvm_module = Module::new();
            let codegen = CodeGen::new(&llvm_module);
            _ = ast.visit(&codegen);

            if emit {
                let llvm_ir = codegen.print_module();
                emit_file(llvm_ir, ReplOutput::LlvmIr);
            } else {
                codegen.dump_module();
            }
        }

        Err(err) => {
            repl_print!("Error: {:?}", err);
        }
    }
}
