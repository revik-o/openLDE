use std::env::var_os;

use bon::Builder;

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
pub struct DisplayEnvironment {
    #[builder(required)]
    wayland_display: Option<String>,
    #[builder(required)]
    x11_display: Option<String>,
}

impl DisplayEnvironment {
    pub fn from_process() -> Self {
        Self::builder()
            .wayland_display(variable("WAYLAND_DISPLAY"))
            .x11_display(variable("DISPLAY"))
            .build()
    }

    pub(crate) fn is_desktop_running(&self) -> bool {
        self.wayland_display.is_some() || self.x11_display.is_some()
    }
}

fn variable(name: &str) -> Option<String> {
    var_os(name)
        .map(|value| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
}
