use std::collections::BTreeMap;
use std::iter::{once, successors};

use bon::Builder;
use openlde_window_management::{
    Placement, Rectangle, Size, WindowIdentifier, WindowList, WindowRecord,
};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::get_parent;
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::popup_placement::{PlacedSurface, popup_parent, popup_placements};
use crate::xdg_shell_handler::names;

pub(crate) type Arrangement = (Option<WindowIdentifier>, Vec<WindowIdentifier>);

const CASCADE_STEP: i32 = 32;

struct ListedToplevel {
    toplevel: ToplevelSurface,
    origin: Option<(i32, i32)>,
}

#[derive(Builder)]
pub(crate) struct WindowRegistry {
    #[builder(default)]
    windows: WindowList,
    #[builder(skip)]
    toplevels: BTreeMap<WindowIdentifier, ListedToplevel>,
    #[builder(default)]
    next_identifier: u64,
}

impl WindowRegistry {
    pub(crate) fn identifier_of(&self, surface: &WlSurface) -> Option<WindowIdentifier> {
        self.toplevels
            .iter()
            .find(|(_, listed)| listed.toplevel.wl_surface() == surface)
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
        let listed = ListedToplevel {
            toplevel,
            origin: None,
        };
        self.toplevels.insert(identifier, listed);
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
            committed_size(self.toplevels.get(&identifier)?.toplevel.wl_surface())
        });
        self.remember_origins();
    }

    pub(crate) fn keep_inside(&mut self, area: Rectangle) {
        let moved: Vec<(WindowIdentifier, Rectangle)> = self
            .windows
            .bottom_to_top()
            .filter_map(|record| {
                let geometry = self.windows.geometry(record.identifier)?;
                Some((record.identifier, inside(geometry, area)))
            })
            .collect();
        moved.into_iter().for_each(|(identifier, geometry)| {
            self.windows.set_geometry(identifier, geometry);
            if let Some(listed) = self.toplevels.get_mut(&identifier) {
                listed.origin = Some((geometry.x, geometry.y));
            }
        });
    }

    pub(crate) fn placed_top_to_bottom(&self) -> impl Iterator<Item = (WlSurface, (i32, i32))> {
        self.stacking().into_iter().rev().flat_map(|identifier| {
            let placed = self.placed_window(identifier);
            placed.into_iter().flat_map(|(surface, origin)| {
                let mut popups = popup_placements(&surface, origin);
                popups.reverse();
                popups.into_iter().chain(once((surface, origin)))
            })
        })
    }

    pub(crate) fn surface_origin(&self, surface: &WlSurface) -> Option<(i32, i32)> {
        self.placed_top_to_bottom()
            .find(|(placed, _)| placed == surface)
            .map(|(_, origin)| origin)
    }

    fn placed_window(&self, identifier: WindowIdentifier) -> Option<PlacedSurface> {
        let listed = self.toplevels.get(&identifier)?;
        Some((listed.toplevel.wl_surface().clone(), listed.origin?))
    }

    pub(crate) fn focused_surface(&self) -> Option<&WlSurface> {
        let listed = self.toplevels.get(&self.windows.focused()?)?;
        Some(listed.toplevel.wl_surface())
    }

    pub(crate) fn focus(&mut self, identifier: WindowIdentifier) -> bool {
        self.windows.focus(identifier)
    }

    pub(crate) fn focus_surface(&mut self, surface: &WlSurface) -> bool {
        self.identifier_of(surface)
            .is_some_and(|identifier| self.windows.focus(identifier))
    }

    pub(crate) fn identifier_of_tree(&self, surface: &WlSurface) -> Option<WindowIdentifier> {
        successors(Some(surface.clone()), |child| {
            get_parent(child).or_else(|| popup_parent(child))
        })
        .find_map(|ancestor| self.identifier_of(&ancestor))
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

    pub(crate) fn arrangement(&self) -> Arrangement {
        (self.windows.focused(), self.stacking())
    }

    fn stacking(&self) -> Vec<WindowIdentifier> {
        self.windows
            .bottom_to_top()
            .map(|record| record.identifier)
            .collect()
    }

    pub(crate) fn snapshot(&self) -> Vec<WindowRecord> {
        self.windows.bottom_to_top().cloned().collect()
    }

    fn remember_origins(&mut self) {
        self.toplevels
            .iter_mut()
            .filter(|(_, listed)| listed.origin.is_none())
            .for_each(|(identifier, listed)| {
                let geometry = self.windows.geometry(*identifier);
                listed.origin = geometry.map(|geometry| (geometry.x, geometry.y));
            });
    }
}

fn inside(window: Rectangle, area: Rectangle) -> Rectangle {
    let place = |position: i32, length: i32, start: i32, available: i32| {
        position
            .min(start.saturating_add(available).saturating_sub(length))
            .max(start)
    };
    Rectangle {
        x: place(window.x, window.width, area.x, area.width),
        y: place(window.y, window.height, area.y, area.height),
        ..window
    }
}
