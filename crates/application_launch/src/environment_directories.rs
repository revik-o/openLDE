use std::env::{split_paths, var_os};
use std::ffi::OsStr;
use std::path::PathBuf;

const DEFAULT_DATA_DIRECTORIES: &str = "/usr/local/share:/usr/share";
const PIXMAPS_DIRECTORY: &str = "/usr/share/pixmaps";

pub(crate) fn icon_base_directories() -> Vec<PathBuf> {
    let non_empty = |name: &str| var_os(name).filter(|value| !value.is_empty());
    directories_for(
        non_empty("XDG_DATA_HOME").map(PathBuf::from),
        non_empty("HOME").map(PathBuf::from),
        &non_empty("XDG_DATA_DIRS").unwrap_or_else(|| DEFAULT_DATA_DIRECTORIES.into()),
    )
}

fn directories_for(
    data_home: Option<PathBuf>,
    home: Option<PathBuf>,
    data_directories: &OsStr,
) -> Vec<PathBuf> {
    let data_home = data_home.or_else(|| home.as_ref().map(|home| home.join(".local/share")));
    data_home
        .map(|directory| directory.join("icons"))
        .into_iter()
        .chain(home.map(|directory| directory.join(".icons")))
        .chain(split_paths(data_directories).map(|directory| directory.join("icons")))
        .chain([PathBuf::from(PIXMAPS_DIRECTORY)])
        .collect()
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::path::PathBuf;

    use super::directories_for;

    #[test]
    fn directories_follow_the_documented_order() {
        let directories = directories_for(
            Some(PathBuf::from("/data")),
            Some(PathBuf::from("/home/user")),
            OsStr::new("/first:/second"),
        );

        assert_eq!(
            directories,
            [
                "/data/icons",
                "/home/user/.icons",
                "/first/icons",
                "/second/icons",
                "/usr/share/pixmaps"
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn data_home_defaults_below_the_home_directory() {
        let directories = directories_for(
            None,
            Some(PathBuf::from("/home/user")),
            OsStr::new("/first"),
        );

        assert_eq!(
            directories.first(),
            Some(&PathBuf::from("/home/user/.local/share/icons"))
        );
    }
}
