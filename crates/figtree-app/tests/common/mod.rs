//! A folder of its own for one test, removed when the test ends, even badly.
use std::path::{Path, PathBuf};

pub struct TempDir(PathBuf);

pub fn temp_dir() -> TempDir {
    let dir = std::env::temp_dir().join(format!("figtree-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).expect("temporary directory");
    TempDir(dir)
}

impl std::ops::Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
