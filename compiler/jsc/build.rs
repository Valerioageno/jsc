use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let out_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set");

    // On GitHub workflow CARGO_TARGET_DIR is set for optimizing disk cleanup
    let target_dir = std::env::var("CARGO_TARGET_DIR").unwrap_or(
        env::current_dir()
            .expect("Failed to read current_dir")
            .join("../../runtime/target/")
            .to_str()
            .expect("Failed to stringify current_dir")
            .to_string(),
    );
    let target_dir = PathBuf::from(target_dir);
    let deps_dir = target_dir.join("x86_64-unknown-linux-musl/release");

    let pattern = format!("{}/libjsc_*.a", deps_dir.to_str().unwrap());

    let mut paths = glob::glob(&pattern).unwrap().filter_map(Result::ok);

    let obj_file = paths.next().expect("Object file not found");

    // Copy to predictable location
    let dest = PathBuf::from(&out_dir).join("jsc_runtime.a");
    fs::copy(&obj_file, &dest).expect("Failed to copy object file");
    println!("cargo:rerun-if-changed=../../runtime/");
}
