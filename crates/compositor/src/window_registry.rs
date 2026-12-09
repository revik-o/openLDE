use std::collections::BTreeMap;
use std::iter::{once, successors};

use bon::Builder;
use openlde_shell_interface::TitleBarPart;
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::{
    Placement, Rectangle, Size, WindowIdentifier, WindowList, WindowRecord,
};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::get_parent;
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::DecorationMode;
use crate::frame_bounds::inside;
use crate::popup_placement::{PlacedSurface, popup_parent, popup_placements};
use crate::title_bar_worker::TitleBarKey;
use crate::window_layer::WindowLayer;
use crate::xdg_shell_handler::{decoration_mode, names};

pub(crate) type Arrangement = (Option<WindowIdentifier>, Vec<WindowIdentifier>);
pub(crate) type TitleBarTarget = (WindowIdentifier, TitleBarPart);

const CASCADE_STEP: i32 = 32;

#[derive(Builder)]
struct ListedToplevel {
    toplevel: ToplevelSurface,
    origin: Option<(i32, i32)>,
    title_bar_height: i32,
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
        let title_bar_height = match decoration_mode(&toplevel) {
            DecorationMode::ServerSide => TitleBarTokens::for_scheme(ColourScheme::DEFAULT)
                .height()
                .cast_signed(),
            DecorationMode::ClientSide => 0,
        };
        let listed = ListedToplevel::builder()
            .toplevel(toplevel)
            .title_bar_height(title_bar_height)
            .build();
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
            let listed = self.toplevels.get(&identifier)?;
            committed_size(listed.toplevel.wl_surface())
                .map(|size| Size::new(size.width, size.height + listed.title_bar_height))
        });
        self.remember_origins();
    }

    pub(crate) fn follow_size(&mut self, surface: &WlSurface, content: Size) -> bool {
        let Some(identifier) = self.identifier_of(surface) else {
            return false;
        };
        let Some(frame) = self.windows.geometry(identifier) else {
            return false;
        };
        let resized = Rectangle {
            width: content.width,
            height: content.height + self.title_bar_height(identifier),
            ..frame
        };
        resized != frame && self.windows.set_geometry(identifier, resized)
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
        moved
            .into_iter()
            .for_each(|(identifier, geometry)| self.set_frame(identifier, geometry));
    }

    pub(crate) fn move_frame(
        &mut self,
        (identifier, x, y): (WindowIdentifier, i32, i32),
        area: Rectangle,
    ) {
        if let Some(frame) = self.windows.geometry(identifier) {
            self.set_frame(identifier, inside(Rectangle { x, y, ..frame }, area));
        }
    }

    fn set_frame(&mut self, identifier: WindowIdentifier, geometry: Rectangle) {
        self.windows.set_geometry(identifier, geometry);
        if let Some(listed) = self.toplevels.get_mut(&identifier) {
            listed.origin = Some((geometry.x, geometry.y));
        }
    }

    pub(crate) fn frame(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.windows.geometry(identifier)
    }

    pub(crate) fn toplevel(&self, identifier: WindowIdentifier) -> Option<&ToplevelSurface> {
        self.toplevels
            .get(&identifier)
            .map(|listed| &listed.toplevel)
    }

    pub(crate) fn layers_top_to_bottom(&self) -> impl Iterator<Item = WindowLayer> {
        self.stacking().into_iter().rev().flat_map(|identifier| {
            let title_bar = self
                .title_bar(identifier)
                .map(|bar| WindowLayer::TitleBar(identifier, bar));
            let placed = self.placed_window(identifier);
            placed
                .into_iter()
                .flat_map(|(surface, origin)| {
                    let mut popups = popup_placements(&surface, origin);
                    popups.reverse();
                    popups.into_iter().chain(once((surface, origin)))
                })
                .map(|(surface, origin)| WindowLayer::Surface(surface, origin))
                .chain(title_bar)
        })
    }

    pub(crate) fn placed_top_to_bottom(&self) -> impl Iterator<Item = PlacedSurface> {
        self.layers_top_to_bottom().filter_map(WindowLayer::surface)
    }

    pub(crate) fn frame_titled(&self, title: &str) -> Option<Rectangle> {
        self.windows
            .bottom_to_top()
            .find(|record| record.title == title)
            .and_then(|record| self.windows.geometry(record.identifier))
    }

    pub(crate) fn title_bar_keys(
        &self,
        hovered: Option<TitleBarTarget>,
    ) -> BTreeMap<WindowIdentifier, TitleBarKey> {
        self.windows
            .bottom_to_top()
            .filter_map(|record| {
                let bar = self.title_bar(record.identifier)?;
                let key =
                    TitleBarKey::builder()
                        .title(record.title.clone())
                        .width(bar.width.cast_unsigned())
                        .scheme(ColourScheme::DEFAULT)
                        .maybe_hovered(hovered.and_then(|(window, part)| {
                            (window == record.identifier).then_some(part)
                        }))
                        .build();
                Some((record.identifier, key))
            })
            .collect()
    }

    fn title_bar(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        let height = self.title_bar_height(identifier);
        let frame = self.windows.geometry(identifier)?;
        (height > 0).then_some(Rectangle { height, ..frame })
    }

    fn title_bar_height(&self, identifier: WindowIdentifier) -> i32 {
        self.toplevels
            .get(&identifier)
            .map_or(0, |listed| listed.title_bar_height)
    }

    pub(crate) fn surface_origin(&self, surface: &WlSurface) -> Option<(i32, i32)> {
        self.placed_top_to_bottom()
            .find(|(placed, _)| placed == surface)
            .map(|(_, origin)| origin)
    }

    fn placed_window(&self, identifier: WindowIdentifier) -> Option<PlacedSurface> {
        let listed = self.toplevels.get(&identifier)?;
        let (horizontal, vertical) = listed.origin?;
        let content_origin = (horizontal, vertical + listed.title_bar_height);
        Some((listed.toplevel.wl_surface().clone(), content_origin))
    }

    pub(crate) fn focused(&self) -> Option<WindowIdentifier> {
        self.windows.focused()
    }

    pub(crate) fn focused_surface(&self) -> Option<&WlSurface> {
        let listed = self.toplevels.get(&self.focused()?)?;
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

    pub(crate) fn remove(&mut self, surface: &WlSurface) -> bool {
        let Some(identifier) = self.identifier_of(surface) else {
            return false;
        };
        self.windows.remove(identifier);
        self.toplevels.remove(&identifier);
        true
    }

    pub(crate) fn geometry(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        let frame = self.windows.geometry(identifier)?;
        let height = self.title_bar_height(identifier);
        Some(Rectangle {
            y: frame.y + height,
            height: frame.height - height,
            ..frame
        })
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
