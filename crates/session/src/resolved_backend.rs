use openlde_configuration::BackendChoice;

use crate::display_environment::DisplayEnvironment;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedBackend {
    Drm,
    Nested,
    Headless,
}

impl ResolvedBackend {
    pub fn choose(choice: BackendChoice, environment: &DisplayEnvironment) -> Self {
        match choice {
            BackendChoice::Nested => Self::Nested,
            BackendChoice::Headless => Self::Headless,
            BackendChoice::Automatic if environment.is_desktop_running() => Self::Nested,
            BackendChoice::Drm | BackendChoice::Automatic => Self::Drm,
        }
    }
}
