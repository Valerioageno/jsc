use std::env;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

/// Mock a temporary project.
pub struct MockProject {
    original_dir: PathBuf,
    temp_dir: TempDir,
}

impl Default for MockProject {
    fn default() -> Self {
        Self::new()
    }
}

impl MockProject {
    /// Create a new temporary project.
    pub fn new() -> Self {
        let original_dir = env::current_dir().expect("Failed to get current directory");
        let temp_dir = tempdir().expect("Failed to create temporary directory");
        std::env::set_current_dir(temp_dir.path()).expect("Failed to change directory");
        Self {
            original_dir,
            temp_dir,
        }
    }

    /// Create a new temporary project with specified files.
    pub fn new_with_files(files: Vec<(&str, &str)>) -> Self {
        let project = Self::new();

        for (file_path, content) in files {
            let path = project.path().join(file_path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("Failed to create directories");
            }
            std::fs::write(path, content).expect("Failed to write file");
        }
        project
    }

    /// Get the path of the temporary project.
    fn path(&self) -> &Path {
        self.temp_dir.path()
    }
}

impl Drop for MockProject {
    fn drop(&mut self) {
        // Set back the current dir in the previous state
        env::set_current_dir(&self.original_dir)
            .expect("Failed to restore the original directory.");
    }
}
