use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{create_dir_all, metadata, read, read_dir, read_to_string, write};
use std::io::Result as InputOutputResult;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use bon::Builder;
use openlde_end_to_end_testing::runtime_directory;
use tempfile::TempDir;

const STAND_IN_BINARY: &[u8] = b"#!/bin/sh\necho openlde-stand-in\n";
const FOREIGN_BINARY: &[u8] = b"#!/bin/sh\necho foreign-binary\n";
const FOREIGN_ENTRY: &[u8] = b"[Desktop Entry]\nName=Foreign\nType=Application\n";
const EXPECTED_KEYS: [&str; 5] = ["Name", "Type", "DesktopNames", "Exec", "TryExec"];

#[derive(Builder)]
struct InstallPaths {
    prefix: PathBuf,
    stand_in: PathBuf,
    binary: PathBuf,
    entry: PathBuf,
}

fn installer_script() -> InputOutputResult<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?
        .join("tools/install_developer_session"))
}

fn prepare_workspace() -> InputOutputResult<(TempDir, InstallPaths)> {
    let directory = runtime_directory("t1064-")?;
    let canonical_root = directory.path().canonicalize()?;
    let prefix = canonical_root.join("prefix");
    create_dir_all(&prefix)?;
    let stand_in = canonical_root.join("stand-in-openlde");
    write(&stand_in, STAND_IN_BINARY)?;
    let paths = InstallPaths::builder()
        .binary(prefix.join("bin/openlde"))
        .entry(prefix.join("share/wayland-sessions/openlde.desktop"))
        .prefix(prefix)
        .stand_in(stand_in)
        .build();
    Ok((directory, paths))
}

fn describe_output(output: &Output) -> String {
    format!(
        "status={:?}, stdout={:?}, stderr={:?}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn run_installer(arguments: &[&OsStr]) -> Result<Output, String> {
    let script =
        installer_script().map_err(|error| format!("cannot locate installer script: {error}"))?;
    if !script.is_file() {
        return Err(format!(
            "installer script does not exist at {}",
            script.display()
        ));
    }
    Command::new(&script)
        .args(arguments)
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("cannot run {}: {error}", script.display()))
}

fn run_installer_successfully(arguments: &[&OsStr]) -> Result<String, String> {
    let output = run_installer(arguments)?;
    if !output.status.success() {
        return Err(format!(
            "installer exited unsuccessfully: {}",
            describe_output(&output)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn install_into(paths: &InstallPaths) -> Result<String, String> {
    run_installer_successfully(&[
        OsStr::new("--prefix"),
        paths.prefix.as_os_str(),
        OsStr::new("--binary"),
        paths.stand_in.as_os_str(),
    ])
}

fn remove_from(prefix: &Path) -> Result<String, String> {
    run_installer_successfully(&[
        OsStr::new("--remove"),
        OsStr::new("--prefix"),
        prefix.as_os_str(),
    ])
}

fn write_foreign_files(prefix: &Path) -> InputOutputResult<(PathBuf, PathBuf)> {
    let foreign_binary = prefix.join("bin/foreign-program");
    let foreign_entry = prefix.join("share/wayland-sessions/foreign.desktop");
    write(&foreign_binary, FOREIGN_BINARY)?;
    write(&foreign_entry, FOREIGN_ENTRY)?;
    Ok((foreign_binary, foreign_entry))
}

fn sorted_files_under(directory: &Path) -> InputOutputResult<Vec<PathBuf>> {
    let mut pending = vec![directory.to_path_buf()];
    let mut files = Vec::new();
    while let Some(current) = pending.pop() {
        for entry in read_dir(&current)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn file_mode(path: &Path) -> InputOutputResult<u32> {
    Ok(metadata(path)?.permissions().mode() & 0o777)
}

fn desktop_entry_fields(contents: &str) -> Option<BTreeMap<&str, &str>> {
    let section: Vec<&str> = contents
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[Desktop Entry]")
        .collect();
    let after_header = section.split_first()?.1;
    let fields = after_header
        .iter()
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect();
    Some(fields)
}

fn selected_entry_values(contents: &str) -> Option<[Option<String>; 5]> {
    let fields = desktop_entry_fields(contents)?;
    Some(EXPECTED_KEYS.map(|key| fields.get(key).map(|value| (*value).to_owned())))
}

fn expected_entry_values(binary_path: &Path) -> [Option<String>; 5] {
    let absolute_binary = binary_path.display().to_string();
    [
        Some("openLDE (development)".to_owned()),
        Some("Application".to_owned()),
        Some("openLDE".to_owned()),
        Some(format!("{absolute_binary} --drm")),
        Some(absolute_binary),
    ]
}

#[test]
fn dry_run_lists_every_file_and_writes_nothing() {
    let (_directory, paths) = prepare_workspace().unwrap();
    let binary_text = paths.binary.display().to_string();
    let entry_text = paths.entry.display().to_string();

    let result = run_installer_successfully(&[
        OsStr::new("--dry-run"),
        OsStr::new("--prefix"),
        paths.prefix.as_os_str(),
        OsStr::new("--binary"),
        paths.stand_in.as_os_str(),
    ]);

    assert!(
        result.is_ok(),
        "dry run must succeed and print planned paths: {:?}",
        result.err()
    );
    let printed = result.unwrap();
    let lines: Vec<&str> = printed.lines().collect();
    let binary_lines = lines
        .iter()
        .filter(|line| line.contains(&binary_text) && !line.contains(&entry_text))
        .count();
    let entry_lines = lines
        .iter()
        .filter(|line| line.contains(&entry_text) && !line.contains(&binary_text))
        .count();
    assert_eq!(
        (binary_lines, entry_lines),
        (1, 1),
        "dry run must print one line with {binary_text:?} and one line with {entry_text:?}, \
         got:\n{printed}"
    );
    let prefix_entries = read_dir(&paths.prefix).unwrap().count();
    assert_eq!(
        prefix_entries, 0,
        "dry run must write nothing into the prefix, found {prefix_entries} entries"
    );
}

#[test]
fn install_writes_the_binary_and_a_session_entry_that_starts_it() {
    let (_directory, paths) = prepare_workspace().unwrap();

    let result = install_into(&paths);

    assert!(
        result.is_ok(),
        "install must succeed with a writable prefix and stand-in binary: {:?}",
        result.err()
    );
    assert_eq!(
        sorted_files_under(&paths.prefix).unwrap(),
        vec![paths.binary.clone(), paths.entry.clone()],
        "install must write exactly the binary and the wayland-sessions entry"
    );
    assert_eq!(
        (
            read(&paths.binary).unwrap(),
            file_mode(&paths.binary).unwrap(),
            file_mode(&paths.entry).unwrap(),
        ),
        (STAND_IN_BINARY.to_vec(), 0o755, 0o644),
        "installed binary bytes and modes of both files must match the specification"
    );
    assert!(
        paths.binary.is_absolute(),
        "installed binary path must be absolute"
    );
    let entry_text = read_to_string(&paths.entry).unwrap();
    assert_eq!(
        selected_entry_values(&entry_text),
        Some(expected_entry_values(&paths.binary)),
        "session entry must define [Desktop Entry] with the expected keys, absolute Exec ending \
         in --drm and absolute TryExec, got:\n{entry_text}"
    );
}

#[test]
fn remove_deletes_only_the_installed_files() {
    let (_directory, paths) = prepare_workspace().unwrap();
    let installed = install_into(&paths);
    assert!(
        installed.is_ok(),
        "install before remove must succeed: {:?}",
        installed.err()
    );
    let (foreign_binary, foreign_entry) = write_foreign_files(&paths.prefix).unwrap();

    let first_remove = remove_from(&paths.prefix);
    assert!(
        first_remove.is_ok(),
        "first remove must succeed: {:?}",
        first_remove.err()
    );
    assert!(
        !paths.binary.exists() && !paths.entry.exists(),
        "remove must delete both installed files"
    );
    let second_remove = remove_from(&paths.prefix);
    assert!(
        second_remove.is_ok(),
        "removing a second time when files are already gone must succeed: {:?}",
        second_remove.err()
    );
    assert_eq!(
        (
            read(&foreign_binary).unwrap(),
            read(&foreign_entry).unwrap()
        ),
        (FOREIGN_BINARY.to_vec(), FOREIGN_ENTRY.to_vec()),
        "remove must leave foreign files in both directories untouched"
    );
}
