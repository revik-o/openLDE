use std::time::{Duration, Instant};

use openlde_window_management::OutputIdentifier;
use smithay::backend::renderer::element::{
    RenderElementStates, default_primary_scanout_output_compare,
};
use smithay::desktop::utils::{
    OutputPresentationFeedback, send_frames_surface_tree, surface_primary_scanout_output, take_presentation_feedback_surface_tree,
    update_surface_primary_scanout_output, with_surfaces_surface_tree,
};
use smithay::output::Output;
use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Monotonic;
use smithay::wayland::compositor::SurfaceData;
use smithay::wayland::presentation::Refresh;

use crate::compositor_state::HeadlessState;
use crate::popup_placement::PlacedSurface;
use crate::presentation_timing::PresentationTiming;

const NANOSECONDS_PER_MILLIHERTZ_SECOND: u64 = 1_000_000_000_000;

impl HeadlessState {
    pub(crate) fn send_primary_frame_feedback(&mut self, states: &RenderElementStates) {
        if let Some(identifier) = self.outputs.primary_identifier() {
            self.send_frame_feedback(states, identifier);
        }
    }

    pub(crate) fn send_frame_feedback(
        &mut self,
        states: &RenderElementStates,
        identifier: OutputIdentifier,
    ) {
        let feedback = self.take_presentation_feedback(states, identifier);
        self.finish_frame(states, identifier);
        feedback.into_iter().for_each(|feedback| {
            self.report_presented((identifier, feedback), PresentationTiming::software());
        });
    }

    pub(crate) fn take_presentation_feedback(
        &self,
        states: &RenderElementStates,
        identifier: OutputIdentifier,
    ) -> Option<OutputPresentationFeedback> {
        if self.session_paused {
            return None;
        }
        let output = self.outputs.output_of(identifier)?;
        let mut feedback = OutputPresentationFeedback::new(output);
        self.shown_surfaces().for_each(|placed| {
            let source = (&placed.0, self.cursor_takes_feedback(&placed, output));
            collect_feedback(source, (output, states), &mut feedback);
        });
        Some(feedback)
    }

    pub(crate) fn report_presented(
        &self,
        (identifier, mut feedback): (OutputIdentifier, OutputPresentationFeedback),
        timing: PresentationTiming,
    ) {
        if let Some(output) = self.outputs.output_of(identifier) {
            let (time, sequence, kind) = timing.resolve(self.clock.now());
            feedback.presented::<_, Monotonic>(time, refresh_of(output), sequence, kind);
        }
    }

    pub(crate) fn finish_frame(
        &mut self,
        states: &RenderElementStates,
        identifier: OutputIdentifier,
    ) {
        if self.session_paused {
            return;
        }
        if let Some(output) = self.outputs.output_of(identifier).cloned() {
            let time = Duration::from(self.clock.now());
            self.headless_screens.shown.record(identifier, states);
            self.shown_surfaces().for_each(|placed| {
                self.record_scanout(&placed, (&output, states));
                self.send_frame_callbacks(&placed, (&output, time));
            });
            self.open_timings.log_presented(states);
            self.frame_observer
                .iter()
                .for_each(|observe| observe(Instant::now()));
        }
        let _ = self.display.flush_clients();
    }

    fn record_scanout(
        &self,
        placed: &PlacedSurface,
        (output, states): (&Output, &RenderElementStates),
    ) {
        if !self.is_pointed_cursor(&placed.0) {
            with_surfaces_surface_tree(&placed.0, |surface, data| {
                update_surface_primary_scanout_output(
                    surface,
                    output,
                    data,
                    None,
                    states,
                    default_primary_scanout_output_compare,
                );
            });
        }
    }

    fn send_frame_callbacks(&self, placed: &PlacedSurface, (output, time): (&Output, Duration)) {
        let cursor = self.is_pointed_cursor(&placed.0);
        let unseen_fallback = self.presenting_output(placed) == Some(output)
            && (cursor || !self.may_show_elsewhere(placed, output));
        let chosen = |surface: &WlSurface, data: &SurfaceData| {
            let recorded = (!cursor)
                .then(|| surface_primary_scanout_output(surface, data))
                .flatten();
            recorded.or_else(|| unseen_fallback.then(|| output.clone()))
        };
        send_frames_surface_tree(&placed.0, output, time, None, chosen);
    }
}

fn collect_feedback(
    (surface, cursor_decision): (&WlSurface, Option<bool>),
    (output, states): (&Output, &RenderElementStates),
    feedback: &mut OutputPresentationFeedback,
) {
    take_presentation_feedback_surface_tree(
        surface,
        feedback,
        |tree_surface, _| {
            cursor_decision
                .unwrap_or_else(|| states.element_was_presented(tree_surface))
                .then(|| output.clone())
        },
        |_, _| Kind::empty(),
    );
}

fn refresh_of(output: &Output) -> Refresh {
    output
        .current_mode()
        .and_then(|mode| u64::try_from(mode.refresh).ok())
        .filter(|refresh| *refresh > 0)
        .map_or(Refresh::Unknown, |refresh| {
            Refresh::fixed(Duration::from_nanos(
                NANOSECONDS_PER_MILLIHERTZ_SECOND / refresh,
            ))
        })
}
