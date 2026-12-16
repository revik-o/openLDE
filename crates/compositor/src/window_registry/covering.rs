use openlde_window_management::{Rectangle, WindowIdentifier, WindowList, WindowState};
use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point, Rectangle as SmithayRectangle, Size};
use smithay::wayland::shell::xdg::ToplevelStateSet;

use super::WindowRegistry;
use crate::corner_mask::{CornerMask, Outline};
use crate::maximize::{floating_geometry, remember_floating_geometry};

impl WindowRegistry {
    pub(crate) fn update_fullscreen_place(&mut self, update: impl FnOnce(&mut WindowList)) {
        update(&mut self.windows);
    }

    pub(crate) fn fullscreen_outputs(
        &self,
        identifier: WindowIdentifier,
    ) -> Option<(String, String)> {
        let (output, returned) = self.windows.fullscreen_outputs(identifier)?;
        Some((output.to_owned(), returned.to_owned()))
    }

    pub(crate) fn fullscreen(&mut self, identifier: WindowIdentifier, area: Rectangle) {
        if !self.is_fullscreen(identifier) {
            self.forget_return_place(identifier);
        }
        self.forget_resize(identifier);
        self.remember_floating(identifier);
        self.cover(identifier, area);
    }

    pub(crate) fn cover(&mut self, identifier: WindowIdentifier, area: Rectangle) {
        if let Some(frame) = self.windows.fullscreen(identifier, area) {
            self.apply_frame(identifier, frame);
        }
    }

    pub(crate) fn fullscreen_identifiers(&self) -> Vec<WindowIdentifier> {
        self.windows
            .bottom_to_top()
            .filter(|record| record.state == WindowState::Fullscreen)
            .map(|record| record.identifier)
            .collect()
    }

    pub(crate) fn is_fullscreen(&self, identifier: WindowIdentifier) -> bool {
        self.state_of(identifier) == Some(WindowState::Fullscreen)
    }

    pub(crate) fn is_covering(&self, identifier: WindowIdentifier) -> bool {
        self.is_fullscreen(identifier) || self.is_maximized(identifier)
    }

    pub(crate) fn content_takes_pointer(
        &self,
        (surface, content): (&WlSurface, Outline),
        (location, scale): (Point<f64, Logical>, f64),
    ) -> bool {
        let fullscreen_frame = self
            .identifier_of(surface)
            .filter(|&identifier| self.is_fullscreen(identifier))
            .and_then(|identifier| self.frame(identifier));
        fullscreen_frame.map_or_else(
            || {
                let pixel = location.to_physical(scale).to_i32_floor::<i32>();
                CornerMask::covering(content, scale).covers_above_bottom_corners(pixel)
            },
            |frame| covers_point(frame, location),
        )
    }

    pub(super) fn state_of(&self, identifier: WindowIdentifier) -> Option<WindowState> {
        self.windows
            .bottom_to_top()
            .find_map(|record| (record.identifier == identifier).then_some(record.state))
    }

    pub(super) fn centring_offset(&self, identifier: WindowIdentifier) -> (i32, i32) {
        let size = self
            .toplevel(identifier)
            .filter(|_| self.is_fullscreen(identifier))
            .and_then(|toplevel| {
                with_renderer_surface_state(toplevel.wl_surface(), |state| state.surface_size())
                    .flatten()
            });
        self.frame(identifier)
            .zip(size)
            .map_or((0, 0), |(frame, size)| {
                (centred(frame.width, size.w), centred(frame.height, size.h))
            })
    }

    pub(super) fn remember_floating(&self, identifier: WindowIdentifier) {
        let floating = self
            .toplevel(identifier)
            .filter(|_| self.is_floating(identifier));
        if let Some(toplevel) = floating {
            remember_floating_geometry(toplevel.wl_surface());
        }
    }

    pub(super) fn shows_covering(&self, identifier: WindowIdentifier) -> bool {
        self.toplevel(identifier).is_some_and(|toplevel| {
            toplevel.with_committed_state(|state| {
                state.is_some_and(|state| holds_covering_state(&state.states))
            })
        })
    }

    pub(super) fn configure_content_size(&self, identifier: WindowIdentifier) {
        let (Some(content), Some(toplevel)) =
            (self.geometry(identifier), self.toplevel(identifier))
        else {
            return;
        };
        let covering = self.is_covering(identifier);
        let floating = floating_geometry(toplevel.wl_surface()).filter(|_| !covering);
        let size = floating.unwrap_or((content.width, content.height));
        let maximized = self.is_maximized(identifier);
        let fullscreen = self.is_fullscreen(identifier);
        toplevel.with_pending_state(|pending| {
            pending.size = Some((size.0.max(1), size.1.max(1)).into());
            set_flag(&mut pending.states, State::Maximized, maximized);
            set_flag(&mut pending.states, State::Fullscreen, fullscreen);
            pending.states.unset(State::Resizing);
        });
        toplevel.send_pending_configure();
    }
}

pub(crate) fn covers_point(area: Rectangle, location: Point<f64, Logical>) -> bool {
    let corner = Point::<i32, Logical>::from((area.x, area.y));
    let size = Size::<i32, Logical>::from((area.width, area.height));
    SmithayRectangle::new(corner, size)
        .to_f64()
        .contains(location)
}

fn centred(available: i32, used: i32) -> i32 {
    (available.saturating_sub(used) / 2).max(0)
}

fn holds_covering_state(states: &ToplevelStateSet) -> bool {
    [State::Maximized, State::Fullscreen]
        .into_iter()
        .any(|covering| states.contains(covering))
}

pub(crate) fn set_flag(states: &mut ToplevelStateSet, state: State, wanted: bool) {
    if wanted {
        states.set(state);
    } else {
        states.unset(state);
    }
}
