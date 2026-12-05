use std::collections::BTreeMap;

use bon::Builder;
use openlde_window_management::{
    Placement, Rectangle, Size, WindowIdentifier, WindowList, WindowRecord,
};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::xdg_shell_handler::names;

const CASCADE_STEP: i32 = 32;

#[derive(Builder)]
pub(crate) struct WindowRegistry {
    #[builder(default)]
    windows: WindowList,
    #[builder(default)]
    toplevels: BTreeMap<WindowIdentifier, ToplevelSurface>,
    #[builder(default)]
    next_identifier: u64,
}

impl WindowRegistry {
    pub(crate) fn identifier_of(&self, surface: &WlSurface) -> Option<WindowIdentifier> {
        self.toplevels
            .iter()
            .find(|(_, toplevel)| toplevel.wl_surface() == surface)
            .map(|(identifier, _)| *identifier)
    }

    pub(crate) fn add(&mut self, toplevel: ToplevelSurface) {
        let identifier = WindowIdentifier::new(self.next_identifier);
        self.next_identifier += 1;
        let (title, application_identifier) = names(toplevel.wl_surface());
        let record = WindowRecord::builder()
            .identifier(identifier)
            .title(title)
            .application_identifier(application_identifier)
            .build();
        self.windows.add(record);
        self.toplevels.insert(identifier, toplevel);
    }

    pub(crate) fn place_waiting(
        &mut self,
        usable_area: Rectangle,
        committed_size: impl Fn(&WlSurface) -> Option<Size>,
    ) {
        let placement = Placement::builder()
            .usable_area(usable_area)
            .cascade_step(CASCADE_STEP)
            .build();
        self.windows.place_waiting(&placement, |identifier| {
            committed_size(self.toplevels.get(&identifier)?.wl_surface())
        });
    }

    pub(crate) fn remove(&mut self, surface: &WlSurface) {
        if let Some(identifier) = self.identifier_of(surface) {
            self.windows.remove(identifier);
            self.toplevels.remove(&identifier);
        }
    }

    pub(crate) fn geometry(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.windows.geometry(identifier)
    }

    pub(crate) fn rename(&mut self, surface: &WlSurface) {
        if let Some(identifier) = self.identifier_of(surface) {
            self.windows.rename(identifier, names(surface));
        }
    }

    pub(crate) fn snapshot(&self) -> Vec<WindowRecord> {
        self.windows.bottom_to_top().cloned().collect()
    }
}
