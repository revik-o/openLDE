use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{create_dir_all, metadata, read_dir, write};
use std::io::Result as InputOutputResult;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use bon::Builder;
use openlde_end_to_end_testing::runtime_directory;
use tempfile::TempDir;

pub const STAND_IN_BINARY: &[u8] = b"#!/bin/sh\necho openlde-stand-in\n";
pub const FOREIGN_BINARY: &[u8] = b"#!/bin/sh\necho foreign-binary\n";
pub const FOREIGN_ENTRY: &[u8] = b"[Desktop Entry]\nName=Foreign\nType=Application\n";
const EXPECTED_KEYS: [&str; 5] = ["Name", "Type", "DesktopNames", "Exec", "TryExec"];

#[derive(Builder)]
pub struct InstallPaths {
    pub prefix: PathBuf,
    pub stand_in: PathBuf,
    pub binary: PathBuf,
    pub entry: PathBuf,
}

fn installer_script() -> InputOutputResult<PathBuf> {
    Ok(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?
        .join("tools/install_developer_session"))
}

pub fn prepare_workspace() -> InputOutputResult<(TempDir, InstallPaths)> {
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

pub fn installer_command(arguments: &[&OsStr]) -> Result<Command, String> {
    let script =
        installer_script().map_err(|error| format!("cannot locate installer script: {error}"))?;
    if !script.is_file() {
        return Err(format!(
            "installer script does not exist at {}",
            script.display()
        ));
    }
    let mut command = Command::new(&script);
    command.args(arguments).stderr(Stdio::piped());
    Ok(command)
}

pub fn run_command_successfully(mut command: Command) -> Result<String, String> {
    let output = command
        .output()
        .map_err(|error| format!("cannot run the installer: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "installer exited unsuccessfully: {}",
            describe_output(&output)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn run_installer_successfully(arguments: &[&OsStr]) -> Result<String, String> {
    run_command_successfully(installer_command(arguments)?)
}

pub fn install_into(paths: &InstallPaths) -> Result<String, String> {
    run_installer_successfully(&[
        OsStr::new("--prefix"),
        paths.prefix.as_os_str(),
        OsStr::new("--binary"),
        paths.stand_in.as_os_str(),
    ])
}

pub fn remove_from(prefix: &Path) -> Result<String, String> {
    run_installer_successfully(&[
        OsStr::new("--remove"),
        OsStr::new("--prefix"),
        prefix.as_os_str(),
    ])
}

pub fn write_foreign_files(prefix: &Path) -> InputOutputResult<(PathBuf, PathBuf)> {
    let foreign_binary = prefix.join("bin/foreign-program");
    let foreign_entry = prefix.join("share/wayland-sessions/foreign.desktop");
    write(&foreign_binary, FOREIGN_BINARY)?;
    write(&foreign_entry, FOREIGN_ENTRY)?;
    Ok((foreign_binary, foreign_entry))
}

pub fn sorted_files_under(directory: &Path) -> InputOutputResult<Vec<PathBuf>> {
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

pub fn file_mode(path: &Path) -> InputOutputResult<u32> {
    Ok(metadata(path)?.permissions().mode() & 0o777)
}

pub fn desktop_entry_fields(contents: &str) -> Option<BTreeMap<&str, &str>> {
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

pub fn selected_entry_values(contents: &str) -> Option<[Option<String>; 5]> {
    let fields = desktop_entry_fields(contents)?;
    Some(EXPECTED_KEYS.map(|key| fields.get(key).map(|value| (*value).to_owned())))
}

pub fn expected_entry_values(binary_path: &Path) -> [Option<String>; 5] {
    let absolute_binary = binary_path.display().to_string();
    [
        Some("openLDE (development)".to_owned()),
        Some("Application".to_owned()),
        Some("openLDE".to_owned()),
        Some(format!("{absolute_binary} --drm")),
        Some(absolute_binary),
    ]
}
