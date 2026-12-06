use std::path::{Path, PathBuf};

use crate::{IconFile, IconFormat};

const EXTENSIONS: [(&str, IconFormat); 2] = [("png", IconFormat::Png), ("svg", IconFormat::Svg)];

pub(crate) fn icon_in_directory(directory: &Path, name: &str) -> Option<IconFile> {
    EXTENSIONS.iter().find_map(|(extension, format)| {
        let path = directory.join(format!("{name}.{extension}"));
        let exists = path.is_file();
        exists.then_some(IconFile {
            path,
            format: *format,
        })
    })
}

pub(crate) fn icon_at_path(path: &Path) -> Option<IconFile> {
    let extension = path.extension().and_then(|value| value.to_str())?;
    EXTENSIONS
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(extension))
        .filter(|_| path.is_file())
        .map(|(_, format)| IconFile {
            path: PathBuf::from(path),
            format: *format,
        })
}
