use chrono::Utc;
use jsc_llvm::codegen::CodeGen;
use jsc_llvm::memory_buffer::MemoryBuffer;
use jsc_llvm::module::Module;
use jsc_llvm::target_machine::{TargetMachine, init_targets};
use jsc_parser::Parser;
use std::io;
use std::io::Write;
use std::path::PathBuf;

use crate::compile::Compiler;

#[macro_export]
/// Log a message in the terminal using the custom REPL formatter.
macro_rules! repl_print {
    ($($arg:tt)*) => {{
        print!(">>> {}", format!($($arg)*));
    }};
}

#[derive(Default, Debug, Clone, PartialEq)]
pub enum ReplOutput {
    Ast,
    Obj,
    LlvmIr,
    #[default]
    Exe,
}

impl From<String> for ReplOutput {
    fn from(s: String) -> Self {
        match s.to_lowercase().as_str() {
            "ast" => ReplOutput::Ast,
            "llvm" | "llvm-ir" => ReplOutput::LlvmIr,
            "obj" => ReplOutput::Obj,
            _ => ReplOutput::default(),
        }
    }
}

pub fn run_repl(output: ReplOutput, emit: bool) {
    println!("Type 'quit' or 'q' to exit the REPL.");
    println!("Type 'compile' or 'c' to generate the output");

    let mut input = String::new();
    let mut multiline_input = String::new();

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

        if trimmed_input.eq_ignore_ascii_case("compile") || trimmed_input.eq_ignore_ascii_case("c")
        {
            repl_print!("Compiling...\n");
            match output {
                ReplOutput::Ast => {
                    repl_print!("AST:\n");
                    parse_program_to_ast(&multiline_input, emit);
                }
                ReplOutput::LlvmIr => {
                    repl_print!("LLVM IR:\n");
                    parse_program_to_llvm(&multiline_input, emit);
                }
                ReplOutput::Obj => {
                    // Never print the object file in the REPL, only emit it to a file.
                    parse_program_to_obj(&multiline_input, true);
                }
                ReplOutput::Exe => {
                    let mut compiler = Compiler::default();
                    compiler.set_source(&multiline_input);
                    if let Err(e) = compiler.compile() {
                        repl_print!("{e:?}\n");
                    }
                }
            }
            multiline_input.clear();
            continue;
        }

        multiline_input.push_str(&trimmed_input);
        multiline_input.push('\n');
    }
}

/// Emit the output to a file with a timestamped name in the `emit/` folder.
fn emit_file(value: &[u8], output: ReplOutput) {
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
        _ => PathBuf::from(format!("emit/{now}.o")),
    };

    if let Err(e) = std::fs::write(&file_name, value) {
        repl_print!(
            "Error writing to file {}: {}",
            file_name.to_string_lossy(),
            e
        );
    } else {
        let file = file_name.to_string_lossy();
        repl_print!("Output written to: {}\n", &file);

        //if output == ReplOutput::Obj {
        //_ = link_elf(&file);
        //}
    }
}

/// Parses a program from the input string and print the corresponding AST.
fn parse_program_to_ast(input: &str, emit: bool) {
    let mut parser = Parser::new(input);

    match parser.parse_module() {
        Ok(ast) => {
            if emit {
                let ast_str = format!("{ast:#?}");
                emit_file(ast_str.as_bytes(), ReplOutput::Ast);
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

    match parser.parse_module() {
        Ok(ast) => {
            let llvm_module = Module::new();
            let codegen = CodeGen::new(&llvm_module);
            _ = ast.visit(&codegen);

            if emit {
                let llvm_ir = codegen.print_module();
                emit_file(llvm_ir.as_bytes(), ReplOutput::LlvmIr);
            } else {
                codegen.dump_module();
            }
        }

        Err(err) => {
            repl_print!("Error: {:?}", err);
        }
    }
}

/// Parses a program from the input string and compile it to an object file.
fn parse_program_to_obj(input: &str, emit: bool) {
    init_targets();

    let mut parser = Parser::new(input);

    match parser.parse_module() {
        Ok(ast) => {
            let llvm_module = Module::new();
            let codegen = CodeGen::new(&llvm_module);
            _ = ast.visit(&codegen);

            if emit {
                let mut buffer = MemoryBuffer::default();
                let target_machine = TargetMachine::default();

                codegen.compile_to_obj(&mut buffer, target_machine);
                let module = codegen.print_module();

                repl_print!("\n");
                repl_print!("LLVM module\n");
                repl_print!("\n");

                for line in module.lines() {
                    repl_print!("{line}\n")
                }

                repl_print!("\n");
                emit_file(buffer.bytes(), ReplOutput::Obj);
            } else {
                codegen.dump_module();
            }
        }

        Err(err) => {
            repl_print!("Error: {:?}", err);
        }
    }
}
