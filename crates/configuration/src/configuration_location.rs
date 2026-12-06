use std::env::var_os;
use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) fn default_configuration_path() -> Option<PathBuf> {
    configuration_home(var_os("XDG_CONFIG_HOME"), var_os("HOME"))
        .map(|home| home.join("openlde").join("config.toml"))
}

fn configuration_home(
    configured: Option<OsString>,
    user_home: Option<OsString>,
) -> Option<PathBuf> {
    absolute_path(configured).or_else(|| absolute_path(user_home).map(|home| home.join(".config")))
}

fn absolute_path(value: Option<OsString>) -> Option<PathBuf> {
    value.map(PathBuf::from).filter(|path| path.is_absolute())
}
