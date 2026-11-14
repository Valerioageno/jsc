use jsc::cli::{CodegenArgs, CodegenPipeline, OptLevel};
use jsc::compile::Compiler;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as ChildCommand, ExitCode, Stdio};

const CONFIG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test262.config.json");
const TEST262_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/test262/test");
const HARNESS_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/harness/assert.js");

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct RunnerConfig {
    /// Glob patterns (relative to `TEST262_ROOT`) selecting the tests to run
    #[serde(default)]
    include: Vec<String>,
}

enum Outcome {
    Pass,
    Fail { exit_code: Option<i32> },
    CompileError(String),
}

fn main() -> ExitCode {
    // Silence the default panic hook's noisy backtrace output: panics from
    // unsupported test262 files are caught in `run_test` and reported as a
    // concise `Outcome::CompileError` instead.
    std::panic::set_hook(Box::new(|_| {}));

    let config_path = Path::new(CONFIG_PATH);

    let config_source = fs::read_to_string(config_path).unwrap_or_else(|err| {
        eprintln!(
            "Failed to read config file '{}': {err}",
            config_path.display()
        );
        std::process::exit(1);
    });

    let config: RunnerConfig = serde_json::from_str(&config_source).unwrap_or_else(|err| {
        eprintln!(
            "Failed to parse config file '{}': {err}",
            config_path.display()
        );
        std::process::exit(1);
    });

    let harness_source = fs::read_to_string(HARNESS_PATH).unwrap_or_else(|err| {
        eprintln!("Failed to read harness file '{HARNESS_PATH}': {err}");
        std::process::exit(1);
    });

    let test262_root = Path::new(TEST262_ROOT);

    let mut selected: Vec<PathBuf> = resolve_globs(test262_root, &config.include)
        .into_iter()
        .collect();
    selected.sort();

    if selected.is_empty() {
        eprintln!("No test262 file matched the configured include patterns");
        return ExitCode::FAILURE;
    }

    let mut pass_count = 0;
    let mut fail_count = 0;

    for test_file in &selected {
        let outcome = run_test(test_file, &harness_source);

        match outcome {
            Outcome::Pass => {
                pass_count += 1;
                println!("PASS  {}", test_file.display());
            }
            Outcome::Fail { exit_code } => {
                fail_count += 1;
                println!(
                    "FAIL  {} (exit code: {})",
                    test_file.display(),
                    exit_code
                        .map(|code| code.to_string())
                        .unwrap_or_else(|| "unknown".to_string())
                );
            }
            Outcome::CompileError(err) => {
                fail_count += 1;
                println!("FAIL  {} (compile error: {err})", test_file.display());
            }
        }
    }

    println!(
        "\n{pass_count} passed, {fail_count} failed, {} total",
        selected.len()
    );

    if fail_count > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn run_test(test_file: &Path, harness_source: &str) -> Outcome {
    let test_source = match fs::read_to_string(test_file) {
        Ok(source) => source,
        Err(err) => return Outcome::CompileError(format!("failed to read test file: {err}")),
    };

    let combined_source = format!("{harness_source}\n{test_source}");

    let input_file = match tempfile::Builder::new().suffix(".js").tempfile() {
        Ok(file) => file,
        Err(err) => {
            return Outcome::CompileError(format!("failed to create temporary input file: {err}"));
        }
    };

    if let Err(err) = fs::write(input_file.path(), combined_source) {
        return Outcome::CompileError(format!("failed to write temporary input file: {err}"));
    }

    let build_dir = match tempfile::tempdir() {
        Ok(dir) => dir,
        Err(err) => {
            return Outcome::CompileError(format!(
                "failed to create temporary build directory: {err}"
            ));
        }
    };

    let codegen = CodegenArgs {
        opt_level: OptLevel::O1,
        pipeline: CodegenPipeline::O1,
    };

    let compiler = Compiler::new_ephemeral(
        &input_file.path().to_string_lossy(),
        codegen,
        build_dir.path().to_owned(),
    );

    match std::panic::catch_unwind(|| compiler.compile()) {
        Ok(Ok(())) => {}
        Ok(Err(err)) => return Outcome::CompileError(format!("{err:?}")),
        Err(_) => return Outcome::CompileError("compiler panicked".to_string()),
    }

    let status = ChildCommand::new(compiler.executable_path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    match status {
        Ok(status) if status.success() => Outcome::Pass,
        Ok(status) => Outcome::Fail {
            exit_code: status.code(),
        },
        Err(err) => Outcome::CompileError(format!("failed to execute compiled test: {err}")),
    }
}

fn resolve_globs(root: &Path, patterns: &[String]) -> std::collections::HashSet<PathBuf> {
    let mut matches = std::collections::HashSet::new();

    for pattern in patterns {
        let full_pattern = root.join(pattern);
        let full_pattern = full_pattern.to_string_lossy();

        match glob::glob(&full_pattern) {
            Ok(paths) => {
                for path in paths.flatten() {
                    matches.insert(path.canonicalize().unwrap_or(path));
                }
            }
            Err(err) => {
                eprintln!("Invalid glob pattern '{full_pattern}': {err}");
            }
        }
    }

    matches
}
