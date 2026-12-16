use openlde_window_management::{OutputLayout, Rectangle, WindowIdentifier};
use smithay::output::Output;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::IsAlive;
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::frame_bounds::overlaps_any;
use crate::maximize::{recall, remember};
use crate::window_registry::set_flag;

#[derive(Clone)]
struct EarlyRequest {
    output: Option<Output>,
}

impl HeadlessState {
    pub(crate) fn fullscreen_on_request(
        &mut self,
        toplevel: &ToplevelSurface,
        output: Option<&WlOutput>,
    ) {
        let wanted = output.and_then(Output::from_resource);
        let Some(window) = self.windows.identifier_of(toplevel.wl_surface()) else {
            self.answer_unlisted(toplevel, Some(EarlyRequest { output: wanted }));
            return;
        };
        self.windows.forget_return_place(window);
        let target = self.target_area(window, wanted.as_ref());
        if let Some(area) = target.filter(|&area| self.already_covers(window, area)) {
            self.remember_fullscreen_outputs(window, (area, wanted.as_ref()));
        }
        let changed = target
            .map(|area| (window, area))
            .filter(|&(window, area)| !self.already_covers(window, area))
            .is_some_and(|(window, area)| {
                let resized = !self.keeps_size(window, area);
                self.enter_fullscreen(window, (area, wanted.as_ref()))
                    .is_ok()
                    && resized
            });
        answer_unchanged(toplevel, changed);
    }

    pub(crate) fn unfullscreen_on_request(&mut self, toplevel: &ToplevelSurface) {
        let Some(window) = self.windows.identifier_of(toplevel.wl_surface()) else {
            self.answer_unlisted(toplevel, None);
            return;
        };
        let changed = self.windows.is_fullscreen(window) && self.leave_fullscreen(window).is_ok();
        answer_unchanged(toplevel, changed);
    }

    pub(crate) fn cover_as_asked_early(&mut self, surface: &WlSurface) {
        let asked = recall::<EarlyRequest>(surface);
        forget_early_request(surface);
        let covered = self
            .windows
            .identifier_of(surface)
            .zip(asked)
            .and_then(|(window, asked)| {
                Some((
                    window,
                    self.target_area(window, asked.output.as_ref())?,
                    asked.output,
                ))
            });
        if let Some((window, area, wanted)) = covered {
            self.remember_fullscreen_outputs(window, (area, wanted.as_ref()));
            self.windows.cover(window, area);
            self.refresh_title_bars(None);
        }
    }

    pub(crate) fn refresh_early_fullscreen(&self, toplevel: &ToplevelSurface) {
        if let Some(asked) = recall::<EarlyRequest>(toplevel.wl_surface()) {
            self.answer_unlisted(toplevel, Some(asked));
        }
    }

    fn answer_unlisted(&self, toplevel: &ToplevelSurface, asked: Option<EarlyRequest>) {
        let area = asked.as_ref().and_then(|asked| {
            self.named_output_area(asked.output.as_ref())
                .or_else(|| self.outputs.primary_area(OutputLayout::logical_geometry))
        });
        remember(toplevel.wl_surface(), asked);
        toplevel.with_pending_state(|pending| {
            pending.size = area.map(|area| (area.width, area.height).into());
            set_flag(&mut pending.states, State::Fullscreen, area.is_some());
        });
        answer_after_initial_configure(toplevel);
    }

    pub(crate) fn cover_fullscreen_windows(&mut self) {
        self.windows
            .fullscreen_identifiers()
            .into_iter()
            .for_each(|window| {
                let frame = self.windows.frame(window);
                let area = self
                    .windows
                    .fullscreen_outputs(window)
                    .and_then(|(output, _)| self.area_named(&output))
                    .or_else(|| self.outputs.primary_area(OutputLayout::logical_geometry));
                if let Some(area) = area.filter(|&area| frame != Some(area)) {
                    self.windows.cover(window, area);
                }
            });
        self.refresh_title_bars(None);
    }

    fn target_area(&self, window: WindowIdentifier, output: Option<&Output>) -> Option<Rectangle> {
        if output.is_some() {
            self.named_output_area(output)
                .or_else(|| self.outputs.primary_area(OutputLayout::logical_geometry))
        } else {
            self.output_area_holding(self.windows.frame(window)?)
        }
    }

    fn already_covers(&self, window: WindowIdentifier, area: Rectangle) -> bool {
        self.windows.is_fullscreen(window) && self.windows.frame(window) == Some(area)
    }

    fn keeps_size(&self, window: WindowIdentifier, area: Rectangle) -> bool {
        let frame = self.windows.frame(window);
        self.windows.is_fullscreen(window)
            && frame.is_some_and(|frame| (frame.width, frame.height) == (area.width, area.height))
    }

    fn enter_fullscreen(
        &mut self,
        window: WindowIdentifier,
        (area, wanted): (Rectangle, Option<&Output>),
    ) -> Result<(), CompositorError> {
        self.end_move_of(window);
        self.remember_fullscreen_outputs(window, (area, wanted));
        self.windows.fullscreen(window, area);
        self.refresh_title_bars(None);
        self.announce_changes()
    }

    fn leave_fullscreen(&mut self, window: WindowIdentifier) -> Result<(), CompositorError> {
        let returned = self
            .windows
            .fullscreen_outputs(window)
            .and_then(|(_, output)| self.area_named(&output))
            .or_else(|| self.outputs.primary_area(OutputLayout::logical_geometry));
        if let Some(area) = returned
            && let Some(usable) = self.outputs.usable_area_holding(area)
        {
            self.windows.update_fullscreen_place(|windows| {
                windows.restore_fullscreen_place(window, (area, usable));
            });
        }
        self.windows.restore(window);
        self.refresh_title_bars(None);
        self.announce_changes()
    }

    fn remember_fullscreen_outputs(
        &mut self,
        window: WindowIdentifier,
        (area, wanted): (Rectangle, Option<&Output>),
    ) {
        let selected = wanted.map(Output::name).or_else(|| {
            self.outputs
                .placed()
                .find(|(_, placed)| *placed == area)
                .map(|(output, _)| output.name())
        });
        let returned = self
            .windows
            .frame(window)
            .and_then(|frame| self.output_area_holding(frame))
            .and_then(|area| self.outputs.placed().find(|(_, placed)| *placed == area))
            .map(|(output, area)| (output.name(), area));
        if let (Some(output), Some((returned, return_area))) = (selected, returned) {
            self.windows.update_fullscreen_place(|windows| {
                windows.remember_fullscreen_outputs(window, (output, returned, return_area));
            });
        }
    }

    fn area_named(&self, name: &str) -> Option<Rectangle> {
        self.outputs
            .placed()
            .find(|(output, _)| output.name() == name)
            .map(|(_, area)| area)
    }

    fn named_output_area(&self, wanted: Option<&Output>) -> Option<Rectangle> {
        wanted.and_then(|output| self.area_named(&output.name()))
    }

    fn output_area_holding(&self, frame: Rectangle) -> Option<Rectangle> {
        let middle = |start: i32, length: i32| start.saturating_add(length / 2);
        let (horizontal, vertical) = (middle(frame.x, frame.width), middle(frame.y, frame.height));
        self.outputs
            .areas()
            .into_iter()
            .map(|(_, area)| area)
            .find(|area| {
                (area.x..area.x.saturating_add(area.width)).contains(&horizontal)
                    && (area.y..area.y.saturating_add(area.height)).contains(&vertical)
            })
            .or_else(|| {
                self.outputs
                    .placed()
                    .find(|(_, area)| overlaps_any(frame, &[*area]))
                    .map(|(_, area)| area)
            })
            .or_else(|| self.outputs.primary_area(OutputLayout::logical_geometry))
    }
}

pub(crate) fn forget_early_request(surface: &WlSurface) {
    if surface.alive() {
        remember::<EarlyRequest>(surface, None);
    }
}

fn answer_after_initial_configure(toplevel: &ToplevelSurface) {
    if toplevel.is_initial_configure_sent() {
        toplevel.send_configure();
    }
}

fn answer_unchanged(toplevel: &ToplevelSurface, changed: bool) {
    if !changed {
        answer_after_initial_configure(toplevel);
    }
}
