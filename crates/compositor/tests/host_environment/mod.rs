use std::ffi::OsString;
use std::path::Path;

pub fn host_environment(runtime_directory: &Path, host_socket: &Path) -> Vec<(String, OsString)> {
    [
        ("XDG_RUNTIME_DIR", OsString::from(runtime_directory)),
        ("WAYLAND_DISPLAY", OsString::from(host_socket)),
        ("LIBGL_ALWAYS_SOFTWARE", OsString::from("1")),
        ("MESA_SHADER_CACHE_DISABLE", OsString::from("true")),
    ]
    .map(|(name, value)| (name.to_owned(), value))
    .to_vec()
}

pub fn removed_host_variables() -> Vec<String> {
    ["WAYLAND_SOCKET", "DISPLAY"].map(String::from).to_vec()
}
