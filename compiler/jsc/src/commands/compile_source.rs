use crate::compile::{Compiler, Config};
use std::env;
use std::path::PathBuf;

pub fn compile_source(entry_point: Option<String>) {
    let absolute_path = env::current_dir().unwrap_or_else(|_| {
        eprintln!("Failed to get current directory");
        std::process::exit(1);
    });

    let entry = entry_point.unwrap_or("index.js".to_string());

    let file_path = absolute_path
        .join(PathBuf::from(entry))
        .to_string_lossy()
        .into_owned();

    println!("Compiling: {file_path}");

    let mut compiler = Compiler::new(Config::default());

    if let Ok(_source) = std::fs::read_to_string(&file_path) {
        let file = format!("file://{file_path}");
        compiler.set_source(&file);

        if let Err(err) = compiler.compile() {
            eprintln!("{err:?}")
        }
    } else {
        eprintln!("{file_path} not found");
    }
}
