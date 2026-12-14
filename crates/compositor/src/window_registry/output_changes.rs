use openlde_window_management::{
    Rectangle, WindowIdentifier, WindowList, WindowRecord, WindowState,
};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;

use super::WindowRegistry;
use crate::frame_bounds::{inside, overlaps_any};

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
            self.windows
                .maximize(identifier, kept.unwrap_or(destination));
            self.windows.set_state(identifier, record.state);
        }
        let target = self.windows.geometry(identifier).map(returned);
        if let Some(target) = target.filter(|target| *target != shown) {
            self.apply_frame(identifier, target);
        }
    }

    pub(crate) fn maximize(&mut self, identifier: WindowIdentifier, usable_area: Rectangle) {
        self.forget_return_place(identifier);
        if let Some(frame) = self.windows.maximize(identifier, usable_area) {
            self.apply_frame(identifier, frame);
        }
    }

    pub(crate) fn identifier_titled(&self, title: &str) -> Option<WindowIdentifier> {
        self.windows
            .bottom_to_top()
            .find(|record| record.title == title)
            .map(|record| record.identifier)
    }

    pub(super) fn resizable_frame(&self, identifier: WindowIdentifier) -> Option<Rectangle> {
        self.windows
            .geometry(identifier)
            .filter(|_| !self.is_maximized(identifier))
    }

    fn apply_frame(&mut self, identifier: WindowIdentifier, frame: Rectangle) {
        self.set_frame(identifier, frame);
        if self.is_maximized(identifier) {
            self.configure_content_size(identifier);
        }
    }

    fn is_maximized(&self, identifier: WindowIdentifier) -> bool {
        self.windows
            .bottom_to_top()
            .any(|record| record.identifier == identifier && record.state == WindowState::Maximized)
    }

    fn configure_content_size(&self, identifier: WindowIdentifier) {
        let (Some(content), Some(toplevel)) =
            (self.geometry(identifier), self.toplevel(identifier))
        else {
            return;
        };
        toplevel.with_pending_state(|pending| {
            pending.size = Some((content.width, content.height).into());
            pending.states.set(State::Maximized);
        });
        toplevel.send_pending_configure();
    }
}
