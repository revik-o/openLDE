use bon::Builder;

use crate::{Rectangle, WindowIdentifier, WindowState};

#[derive(Builder, Debug)]
pub struct WindowRecord {
    pub identifier: WindowIdentifier,
    #[builder(into)]
    pub title: String,
    #[builder(into)]
    pub application_identifier: String,
    #[builder(default)]
    pub state: WindowState,
    #[builder(skip)]
    pub(crate) floating_geometry: Option<Rectangle>,
    #[builder(skip)]
    pub(crate) maximized_geometry: Option<Rectangle>,
    #[builder(skip)]
    pub(crate) parent: Option<WindowIdentifier>,
}

impl WindowRecord {
    pub(crate) fn set_state(&mut self, state: WindowState) {
        self.state = state;
        if state == WindowState::Normal {
            self.maximized_geometry = None;
        }
    }
}
