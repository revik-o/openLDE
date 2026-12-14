use std::time::Duration;

use openlde_window_management::{
    OutputIdentifier, OutputLayout, OutputRemoval, OutputReturn, Rectangle,
};
use smithay::backend::input::InputTime;
use smithay::reexports::calloop::LoopHandle;
use smithay::utils::SERIAL_COUNTER;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::frame_bounds::overlaps_any;
use crate::frame_retry::schedule_after;
use crate::host_following::captured_like;

const RETIRED_GLOBAL_LIFETIME: Duration = Duration::from_secs(10);

impl HeadlessState {
    pub(crate) fn disconnect_output(
        &mut self,
        identifier: OutputIdentifier,
    ) -> Result<(), CompositorError> {
        let before = self.outputs.areas();
        let (output, global) = self.outputs.disconnect(&self.display, identifier)?;
        let name = output.name();
        self.retired_outputs.retire(output, global);
        self.headless_screens.forget(identifier);
        self.follow_primary_capture();
        if let Some(removed) = area_of(&before, identifier) {
            self.end_displaced_move(removed);
            self.move_windows_off((removed, name), &before);
        }
        self.keep_pointer_on_outputs();
        self.refresh_title_bars(None);
        self.announce_changes()
    }

    pub(crate) fn maximize_window(&mut self, title: &str) -> Result<(), CompositorError> {
        let identifier = self
            .windows
            .identifier_titled(title)
            .ok_or(CompositorError::Unavailable)?;
        let usable_area = self
            .windows
            .frame(identifier)
            .and_then(|frame| self.outputs.usable_area_holding(frame))
            .ok_or(CompositorError::Unavailable)?;
        self.windows.maximize(identifier, usable_area);
        self.refresh_title_bars(None);
        self.announce_changes()
    }

    pub(crate) fn schedule_timers(&mut self, loop_handle: &LoopHandle<'static, Self>) {
        self.schedule_retries(loop_handle);
        self.retired_outputs.reclaim();
        let scheduled = self
            .retired_outputs
            .take_unscheduled()
            .into_iter()
            .try_for_each(|global| {
                schedule_after(loop_handle, RETIRED_GLOBAL_LIFETIME, move |state| {
                    state.display.remove_global::<Self>(global.clone());
                    state.retired_outputs.forget_global(&global);
                })
            });
        self.stop_on_failure(scheduled);
    }

    pub(crate) fn follow_primary_capture(&mut self) {
        if let Some(record) = self.outputs.primary_record() {
            self.offscreen.follow(captured_like(&record));
        }
    }

    fn end_displaced_move(&mut self, removed: Rectangle) {
        let Some(dragged) = self.dragged_window else {
            return;
        };
        let displaced = |position: f64| position >= f64::from(removed.x);
        let areas = self.output_areas();
        let window = self.windows.frame(dragged).is_some_and(|frame| {
            displaced(f64::from(frame.x) + f64::from(frame.width) / 2.0)
                || !overlaps_any(frame, &areas)
        });
        let pointer = self
            .pointer_location
            .is_some_and(|location| displaced(location.x));
        if let Some(held) = self.seat.get_pointer()
            && (window || pointer)
        {
            held.unset_grab(self, SERIAL_COUNTER.next_serial(), InputTime::now());
        }
    }

    pub(crate) fn return_windows(&mut self, identifier: OutputIdentifier, name: String) {
        let Some(area) = area_of(&self.outputs.areas(), identifier) else {
            return;
        };
        let Some(usable_area) = self.outputs.usable_area_holding(area) else {
            return;
        };
        let change = OutputReturn::builder()
            .output(name)
            .area(area)
            .usable_area(usable_area)
            .build();
        self.windows
            .follow(|windows| windows.follow_output_return(change));
    }

    fn move_windows_off(
        &mut self,
        (removed, name): (Rectangle, String),
        before: &[(OutputIdentifier, Rectangle)],
    ) {
        let after = self.outputs.areas();
        let Some(destination) = self.outputs.primary_area(OutputLayout::usable_area) else {
            return;
        };
        let shifted = before
            .iter()
            .filter_map(|&(identifier, old)| Some((old, area_of(&after, identifier)?)))
            .collect();
        let change = OutputRemoval::builder()
            .removed(removed)
            .destination(destination)
            .removed_output(name)
            .shifted(shifted)
            .build();
        self.windows
            .follow(|windows| windows.follow_output_removal(change));
        self.bring_back_windows();
    }

    pub(crate) fn bring_back_windows(&mut self) {
        let areas = self.output_areas();
        if let Some(destination) = self.outputs.primary_area(OutputLayout::usable_area) {
            self.windows.bring_back(&areas, destination);
        }
    }

    fn output_areas(&self) -> Vec<Rectangle> {
        self.outputs.placed().map(|(_, area)| area).collect()
    }

    fn keep_pointer_on_outputs(&mut self) {
        let displaced = self
            .pointer_location
            .filter(|location| self.outputs.scale_at(location.x, location.y).is_none())
            .and_then(|location| self.outputs.clamp(location));
        if let Some(location) = displaced {
            self.move_pointer(location, InputTime::now());
        }
    }
}

fn area_of(areas: &[(OutputIdentifier, Rectangle)], wanted: OutputIdentifier) -> Option<Rectangle> {
    areas
        .iter()
        .find(|(identifier, _)| *identifier == wanted)
        .map(|(_, area)| *area)
}
