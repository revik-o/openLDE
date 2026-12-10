use std::ffi::{OsStr, OsString};
use std::fs::{File, Permissions, set_permissions};
use std::io::Result as IoResult;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use openlde_input::TerminalChoice;
use tempfile::tempdir;

const EXECUTABLE_MODE: u32 = 0o755;

fn install(directory: &Path, name: impl AsRef<Path>) -> IoResult<()> {
    let program = directory.join(name);
    File::create(&program)?;
    set_permissions(&program, Permissions::from_mode(EXECUTABLE_MODE))
}

fn program_for(directory: &Path, preferred: Option<&OsStr>) -> Option<PathBuf> {
    TerminalChoice::builder()
        .preferred(preferred.map(OsStr::to_owned))
        .search_path(directory.as_os_str().to_owned())
        .build()
        .program()
}

#[test]
fn terminal_is_the_preferred_one_or_the_first_installed() -> IoResult<()> {
    let installed = tempdir()?;
    install(installed.path(), "konsole")?;
    install(installed.path(), "kitty")?;
    let empty = tempdir()?;

    assert_eq!(
        program_for(installed.path(), None),
        Some(installed.path().join("kitty")),
        "without a preference the first installed candidate is kitty"
    );
    assert_eq!(
        program_for(installed.path(), Some(OsStr::new("konsole"))),
        Some(installed.path().join("konsole")),
        "an installed preference wins"
    );
    assert_eq!(
        program_for(installed.path(), Some(OsStr::new("missing_terminal"))),
        Some(installed.path().join("kitty")),
        "a preference that is not installed falls back to kitty"
    );
    assert_eq!(
        program_for(empty.path(), None),
        None,
        "an empty search path has no terminal"
    );
    Ok(())
}

#[test]
fn non_utf8_preferred_terminal_that_exists_is_chosen() -> IoResult<()> {
    let name = OsString::from_vec(b"term\xff".to_vec());
    let installed = tempdir()?;
    install(installed.path(), &name)?;
    install(installed.path(), "kitty")?;

    assert_eq!(
        program_for(installed.path(), Some(&name)),
        Some(installed.path().join(&name)),
        "an installed preference that is not UTF-8 wins over the candidates"
    );
    Ok(())
}

#[test]
fn non_utf8_preferred_terminal_that_is_missing_falls_back_to_the_search_path() -> IoResult<()> {
    let missing = OsString::from_vec(b"missing_terminal\xff".to_vec());
    let installed = tempdir()?;
    install(installed.path(), "konsole")?;
    install(installed.path(), "kitty")?;

    assert_eq!(
        program_for(installed.path(), Some(&missing)),
        Some(installed.path().join("kitty")),
        "a preference that is not UTF-8 and not installed falls back to kitty"
    );
    Ok(())
}
