use crate::compile::{Compiler, Config};

pub fn compile_source(source: Option<String>) {
    let file_path = source.unwrap_or("index.js".to_string());

    println!("Compiling: {file_path}");

    let mut compiler = Compiler::new(Config::default());

    if let Ok(source) = std::fs::read_to_string(&file_path) {
        compiler.set_source(&source);

        if let Err(err) = compiler.compile() {
            eprintln!("{err:?}")
        }
    } else {
        eprintln!("{file_path} not found");
    }
}
