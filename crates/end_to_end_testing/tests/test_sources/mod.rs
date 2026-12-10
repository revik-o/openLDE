use std::fs::read_dir;
use std::io::Result as InputOutputResult;
use std::path::{Path, PathBuf};

pub fn rust_files_under(directory: &Path) -> InputOutputResult<Vec<PathBuf>> {
    read_dir(directory)?.try_fold(Vec::new(), |mut files, entry| {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(rust_files_under(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
        Ok(files)
    })
}

pub fn files_of_every_tests_directory() -> InputOutputResult<Vec<PathBuf>> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    read_dir(crates)?.try_fold(Vec::new(), |mut files, entry| {
        let tests = entry?.path().join("tests");
        if tests.is_dir() {
            files.extend(rust_files_under(&tests)?);
        }
        Ok(files)
    })
}
