mod developer_install_support;

use std::ffi::OsStr;
use std::fs::{create_dir_all, read, read_dir, read_to_string, write};

use developer_install_support::{
    FOREIGN_BINARY, FOREIGN_ENTRY, InstallPaths, STAND_IN_BINARY, desktop_entry_fields,
    expected_entry_values, file_mode, install_into, installer_command, prepare_workspace,
    remove_from, run_command_successfully, run_installer_successfully, selected_entry_values,
    sorted_files_under, write_foreign_files,
};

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

#[test]
fn dry_run_uses_the_target_directory_cargo_reports() {
    let (directory, paths) = prepare_workspace().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let cargo_home = root.join(".cargo");
    let build_directory = root.join("configured-target");
    create_dir_all(&cargo_home).unwrap();
    write(
        cargo_home.join("config.toml"),
        format!("[build]\ntarget-dir = \"{}\"\n", build_directory.display()),
    )
    .unwrap();
    let mut command = installer_command(&[
        OsStr::new("--dry-run"),
        OsStr::new("--prefix"),
        paths.prefix.as_os_str(),
    ])
    .unwrap();
    command
        .env("CARGO_HOME", &cargo_home)
        .env_remove("CARGO_TARGET_DIR")
        .env_remove("CARGO_BUILD_TARGET_DIR");

    let result = run_command_successfully(command);

    let built_binary = build_directory
        .join("release/openlde")
        .display()
        .to_string();
    assert!(
        result
            .as_ref()
            .is_ok_and(|printed| printed.contains(&built_binary)),
        "dry run without --binary must name the binary to build, {built_binary:?}, under the \
         target directory cargo reports, got: {result:?}"
    );
    assert!(!build_directory.exists(), "dry run must build nothing");
}

#[test]
fn execute_path_with_a_space_is_quoted() {
    let (directory, paths) = prepare_workspace().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let prefix = root.join("prefix with 100% space");
    let binary = prefix.join("bin/openlde").display().to_string();
    let awkward_paths = InstallPaths::builder()
        .binary(prefix.join("bin/openlde"))
        .entry(prefix.join("share/wayland-sessions/openlde.desktop"))
        .prefix(prefix)
        .stand_in(paths.stand_in)
        .build();

    let result = install_into(&awkward_paths);

    assert!(
        result.is_ok(),
        "install into a prefix with a space and a percent sign must succeed: {:?}",
        result.err()
    );
    let entry_text = read_to_string(&awkward_paths.entry).unwrap();
    let fields = desktop_entry_fields(&entry_text).unwrap();
    let quoted_binary = format!("\"{}\"", binary.replace('%', "%%"));
    assert_eq!(
        (fields.get("Exec").copied(), fields.get("TryExec").copied()),
        (
            Some(format!("{quoted_binary} --drm").as_str()),
            Some(binary.as_str())
        ),
        "Exec must quote the path and double its percent sign; TryExec is a plain string value, \
         so it names the file as it is, got:\n{entry_text}"
    );
}
