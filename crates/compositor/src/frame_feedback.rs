use std::time::{Duration, Instant};

use openlde_window_management::OutputIdentifier;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::desktop::utils::{
    OutputPresentationFeedback, send_frames_surface_tree, take_presentation_feedback_surface_tree,
};
use smithay::output::Output;
use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Monotonic;
use smithay::wayland::presentation::Refresh;

use crate::compositor_state::HeadlessState;
use crate::popup_placement::PlacedSurface;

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
        if self.session_paused {
            return;
        }
        if let Some(output) = self.outputs.output_of(identifier).cloned() {
            let time = Duration::from(self.clock.now());
            let mut feedback = OutputPresentationFeedback::new(&output);
            self.shown_surfaces().for_each(|placed| {
                self.send_frame_callbacks(&placed, (&output, time));
                let source = (&placed.0, self.cursor_takes_feedback(&placed, &output));
                collect_feedback(source, (&output, states), &mut feedback);
            });
            feedback.presented::<_, Monotonic>(
                self.clock.now(),
                refresh_of(&output),
                0,
                Kind::empty(),
            );
            self.open_timings.log_presented(states);
            self.frame_observer
                .iter()
                .for_each(|observe| observe(Instant::now()));
        }
        let _ = self.display.flush_clients();
    }

    fn send_frame_callbacks(&self, placed: &PlacedSurface, (output, time): (&Output, Duration)) {
        if self.presenting_output(placed) == Some(output) {
            let always = |_: &WlSurface, _: &_| Some(output.clone());
            send_frames_surface_tree(&placed.0, output, time, None, always);
        }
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
