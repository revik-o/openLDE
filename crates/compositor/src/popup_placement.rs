use openlde_window_management::OutputLayout;
use smithay::desktop::{PopupKind, PopupManager};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Rectangle};
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, SurfaceCachedState, XdgPopupSurfaceData,
};

use crate::compositor_state::HeadlessState;

pub(crate) type PlacedSurface = (WlSurface, (i32, i32));

const FARTHEST_COORDINATE: i32 = 1 << 24;

pub(crate) fn popup_placements(root: &WlSurface, origin: (i32, i32)) -> Vec<PlacedSurface> {
    let root_geometry = geometry_location(root);
    PopupManager::popups_for_surface(root)
        .map(|(popup, location)| {
            let own_geometry = geometry_location(popup.wl_surface());
            (
                popup.wl_surface().clone(),
                (
                    bounded_sum([origin.0, root_geometry.0, location.x, -own_geometry.0]),
                    bounded_sum([origin.1, root_geometry.1, location.y, -own_geometry.1]),
                ),
            )
        })
        .collect()
}

fn geometry_location(surface: &WlSurface) -> (i32, i32) {
    with_states(surface, |states| {
        states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry
            .map_or((0, 0), |geometry| {
                (bounded(geometry.loc.x), bounded(geometry.loc.y))
            })
    })
}

fn bounded(coordinate: i32) -> i32 {
    coordinate.clamp(-FARTHEST_COORDINATE, FARTHEST_COORDINATE)
}

fn bounded_sum<const COUNT: usize>(terms: [i32; COUNT]) -> i32 {
    bounded(terms.into_iter().map(bounded).sum())
}

pub(crate) fn popup_parent(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |states| {
        states
            .data_map
            .get::<XdgPopupSurfaceData>()
            .and_then(|data| data.lock().ok())
            .and_then(|attributes| attributes.parent.clone())
    })
}

impl HeadlessState {
    pub(crate) fn constrain_popup(&self, surface: &PopupSurface, positioner: PositionerState) {
        let geometry = self.unconstrained_geometry(surface, &positioner);
        surface.with_pending_state(|state| {
            state.geometry = geometry;
            state.positioner = positioner;
        });
    }

    pub(crate) fn send_initial_popup_configure(&mut self, committed: &WlSurface) {
        self.popups.commit(committed);
        self.popups
            .find_popup(committed)
            .and_then(|popup| popup_surface(&popup))
            .filter(|surface| !surface.is_initial_configure_sent())
            .into_iter()
            .for_each(|surface| {
                let _ = surface.send_configure();
            });
    }

    fn unconstrained_geometry(
        &self,
        surface: &PopupSurface,
        positioner: &PositionerState,
    ) -> Rectangle<i32, Logical> {
        surface
            .get_parent_surface()
            .and_then(|parent| self.popup_target(&parent))
            .map_or_else(
                || positioner.get_geometry(),
                |target| positioner.get_unconstrained_geometry(target),
            )
    }

    fn popup_target(&self, parent: &WlSurface) -> Option<Rectangle<i32, Logical>> {
        let (surface_horizontal, surface_vertical) = self.windows.surface_origin(parent)?;
        let (inset_horizontal, inset_vertical) = geometry_location(parent);
        let horizontal = bounded_sum([surface_horizontal, inset_horizontal]);
        let vertical = bounded_sum([surface_vertical, inset_vertical]);
        let area = self.outputs.primary_area(OutputLayout::logical_geometry)?;
        Some(Rectangle::new(
            (area.x - horizontal, area.y - vertical).into(),
            (area.width, area.height).into(),
        ))
    }
}

fn popup_surface(popup: &PopupKind) -> Option<PopupSurface> {
    match popup {
        PopupKind::Xdg(surface) => Some(surface.clone()),
        PopupKind::InputMethod(_) => None,
    }
}
