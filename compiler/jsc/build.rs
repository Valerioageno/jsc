use std::path::Path;
use std::{env, fs};

fn main() {
    let out_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let current_dir = env::current_dir().unwrap();
    let deps_dir = current_dir.join("../../runtime/target/x86_64-unknown-linux-musl/release");

    let pattern = format!("{}/libjsc_*.a", deps_dir.to_str().unwrap());

    let mut paths = glob::glob(&pattern).unwrap().filter_map(Result::ok);

    let obj_file = paths.next().expect("Object file not found");

    // Copy to predictable location
    let dest = Path::new(&out_dir).join("jsc_runtime.a");
    fs::copy(&obj_file, &dest).expect("Failed to copy object file");
    println!("cargo:rerun-if-changed=../../runtime/");
}
