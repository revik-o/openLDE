use std::path::{Path, absolute};

pub(crate) fn file_uri(path: &Path) -> String {
    let encoded: String = absolute(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect();
    format!("file://{encoded}")
}
