use std::mem::replace;

use openlde_window_management::{
    OutputIdentifier, Rectangle, WindowIdentifier, WindowList, WindowRecord, WindowState,
};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;

use super::{WindowRegistry, decorated_bar_height};
use crate::frame_bounds::{inside, overlaps_any};
use crate::maximize::{floating_geometry, remember_floating_geometry};
use crate::output_registry::OutputRegistry;

pub(crate) type HeldWindows = (OutputIdentifier, Rectangle, Vec<WindowIdentifier>);

impl WindowRegistry {
    pub(crate) fn follow(
        &mut self,
        change: impl FnOnce(&mut WindowList) -> Vec<(WindowIdentifier, Rectangle)>,
    ) {
        change(&mut self.windows)
            .into_iter()
            .for_each(|(identifier, frame)| self.apply_frame(identifier, frame));
    }

    pub(crate) fn forget_return_place(&mut self, identifier: WindowIdentifier) {
        self.windows.forget_return_place(identifier);
    }

    pub(crate) fn bring_back(&mut self, outputs: &[Rectangle], destination: Rectangle) {
        self.snapshot()
            .into_iter()
            .for_each(|record| self.bring_back_window(&record, (outputs, destination)));
    }

    fn bring_back_window(
        &mut self,
        record: &WindowRecord,
        (outputs, destination): (&[Rectangle], Rectangle),
    ) {
        let identifier = record.identifier;
        let Some(shown) = self.windows.geometry(identifier) else {
            return;
        };
        let returned = |frame: Rectangle| {
            if overlaps_any(frame, outputs) {
                frame
            } else {
                inside(frame, destination)
            }
        };
        if let Some(floating) = self.windows.restore(identifier) {
            self.windows.set_geometry(identifier, returned(floating));
            let kept = Some(shown).filter(|&shown| overlaps_any(shown, outputs));
            let usable_area = kept.unwrap_or(destination);
            self.refit((identifier, shown), (usable_area, record.state));
            return;
        }
        let target = self.windows.geometry(identifier).map(returned);
        if let Some(target) = target.filter(|target| *target != shown) {
            self.apply_frame(identifier, target);
        }
    }

    pub(crate) fn windows_held_by(
        &self,
        output: OutputIdentifier,
        holding: impl Fn(Rectangle) -> Option<OutputIdentifier>,
    ) -> Vec<WindowIdentifier> {
        self.windows
            .bottom_to_top()
            .filter_map(|record| {
                let frame = self.windows.geometry(record.identifier)?;
                (holding(frame) == Some(output)).then_some(record.identifier)
            })
            .collect()
    }

    pub(crate) fn follow_layout(
        &mut self,
        held: Vec<HeldWindows>,
        (changed, outputs): (OutputIdentifier, &OutputRegistry),
    ) {
        held.into_iter()
            .for_each(|held| self.follow_held(held, (changed, outputs)));
    }

    fn follow_held(
        &mut self,
        (output, before, windows): HeldWindows,
        (changed, outputs): (OutputIdentifier, &OutputRegistry),
    ) {
        if output == changed {
            if let Some(usable_area) = outputs.usable_area_of(output) {
                self.refit_held(windows, usable_area);
            }
        } else if let Some(after) = outputs.logical_area(output)
            && after != before
        {
            self.shift_held(&windows, (before, after));
        }
    }

    fn shift_held(&mut self, held: &[WindowIdentifier], shift: (Rectangle, Rectangle)) {
        held.iter()
            .for_each(|&identifier| self.shift_resize(identifier, shift));
        self.follow(|windows| windows.follow_output_move(held, shift));
    }

    fn refit_held(&mut self, held: Vec<WindowIdentifier>, usable_area: Rectangle) {
        held.into_iter().for_each(|identifier| {
            let Some(shown) = self.windows.geometry(identifier) else {
                return;
            };
            if self.is_maximized(identifier) {
                self.refit((identifier, shown), (usable_area, WindowState::Maximized));
            } else {
                self.set_frame(identifier, inside(shown, usable_area));
            }
        });
    }

    fn refit(
        &mut self,
        (identifier, shown): (WindowIdentifier, Rectangle),
        (usable_area, state): (Rectangle, WindowState),
    ) {
        self.windows.maximize(identifier, usable_area);
        self.windows.set_state(identifier, state);
        let target = self.windows.geometry(identifier);
        if let Some(target) = target.filter(|target| *target != shown) {
            self.apply_frame(identifier, target);
        }
    }

    pub(crate) fn maximize(&mut self, identifier: WindowIdentifier, usable_area: Rectangle) {
        self.forget_return_place(identifier);
        self.forget_resize(identifier);
        let floating = self
            .toplevel(identifier)
            .filter(|_| self.is_floating(identifier));
        if let Some(toplevel) = floating {
            remember_floating_geometry(toplevel.wl_surface());
        }
        if let Some(frame) = self.windows.maximize(identifier, usable_area) {
            self.apply_frame(identifier, frame);
        }
    }

    pub(crate) fn restore(&mut self, identifier: WindowIdentifier) {
        self.forget_return_place(identifier);
        if let Some(frame) = self.windows.restore(identifier) {
            self.set_frame(identifier, frame);
            self.configure_content_size(identifier);
        }
    }

    pub(crate) fn identifier_titled(&self, title: &str) -> Option<WindowIdentifier> {
        self.windows
            .bottom_to_top()
            .find(|record| record.title == title)
            .map(|record| record.identifier)
    }

    pub(crate) fn resizable_frame(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.windows
            .geometry(identifier)
            .filter(|_| self.is_floating(identifier))
    }

    fn is_floating(&self, identifier: WindowIdentifier) -> bool {
        !self.is_maximized(identifier) && !self.shows_maximized(identifier)
    }

    fn shows_maximized(&self, identifier: WindowIdentifier) -> bool {
        self.toplevel(identifier).is_some_and(|toplevel| {
            toplevel.with_committed_state(|state| {
                state.is_some_and(|state| state.states.contains(State::Maximized))
            })
        })
    }

    fn apply_frame(&mut self, identifier: WindowIdentifier, frame: Rectangle) {
        self.set_frame(identifier, frame);
        if self.is_maximized(identifier) {
            self.configure_content_size(identifier);
        }
    }

    pub(crate) fn is_maximized(&self, identifier: WindowIdentifier) -> bool {
        self.windows
            .bottom_to_top()
            .any(|record| record.identifier == identifier && record.state == WindowState::Maximized)
    }

    pub(super) fn follow_decoration(&mut self, identifier: WindowIdentifier) -> bool {
        let changed = self.toplevels.get_mut(&identifier).is_some_and(|listed| {
            let height = decorated_bar_height(&listed.toplevel);
            replace(&mut listed.title_bar_height, height) != height
        });
        if changed && self.is_maximized(identifier) {
            self.configure_content_size(identifier);
        }
        changed
    }

    fn configure_content_size(&self, identifier: WindowIdentifier) {
        let (Some(content), Some(toplevel)) =
            (self.geometry(identifier), self.toplevel(identifier))
        else {
            return;
        };
        let maximized = self.is_maximized(identifier);
        let floating = floating_geometry(toplevel.wl_surface()).filter(|_| !maximized);
        let (width, height) = floating.unwrap_or((content.width, content.height));
        toplevel.with_pending_state(|pending| {
            pending.size = Some((width.max(1), height.max(1)).into());
            if maximized {
                pending.states.set(State::Maximized);
            } else {
                pending.states.unset(State::Maximized);
            }
            pending.states.unset(State::Resizing);
        });
        toplevel.send_pending_configure();
    }
}
