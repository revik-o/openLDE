use bon::Builder;

use crate::fullscreen_place::FullscreenPlace;
use crate::output_return::ReturnPlace;
use crate::{Rectangle, WindowIdentifier, WindowState};

#[derive(Builder, Clone, Debug)]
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
    pub(crate) fullscreen_geometry: Option<Rectangle>,
    #[builder(skip)]
    pub(crate) parent: Option<WindowIdentifier>,
    #[builder(skip)]
    pub(crate) return_place: Option<ReturnPlace>,
    #[builder(skip)]
    pub(crate) fullscreen_place: Option<FullscreenPlace>,
}

impl WindowRecord {
    pub(crate) fn geometry(&self) -> Option<Rectangle> {
        self.fullscreen_geometry
            .or(self.maximized_geometry)
            .or(self.floating_geometry)
    }

    pub(crate) fn set_geometry(&mut self, geometry: Rectangle) {
        if self.state == WindowState::Fullscreen || self.fullscreen_geometry.is_some() {
            self.fullscreen_geometry = Some(geometry);
        } else if self.state == WindowState::Maximized || self.maximized_geometry.is_some() {
            self.maximized_geometry = Some(geometry);
        } else {
            self.floating_geometry = Some(geometry);
        }
    }

    pub(crate) fn set_state(&mut self, state: WindowState) {
        self.state = state;
        if state == WindowState::Normal {
            self.maximized_geometry = None;
        }
        if !matches!(state, WindowState::Fullscreen | WindowState::Minimized) {
            self.fullscreen_geometry = None;
            self.fullscreen_place = None;
        }
    }

    pub(crate) fn enter_fullscreen(&mut self, area: Rectangle) {
        self.set_state(WindowState::Fullscreen);
        self.fullscreen_geometry = Some(area);
    }

    pub(crate) fn leave_fullscreen(&mut self) -> Option<Rectangle> {
        self.fullscreen_geometry = None;
        let earlier = if self.maximized_geometry.is_some() {
            WindowState::Maximized
        } else {
            WindowState::Normal
        };
        let unplugged = self
            .fullscreen_place
            .as_ref()
            .and_then(|place| place.unplugged_return(self.maximized_geometry.is_some()));
        self.set_state(earlier);
        self.return_place = unplugged.or(self.return_place.take());
        self.geometry()
    }
}
