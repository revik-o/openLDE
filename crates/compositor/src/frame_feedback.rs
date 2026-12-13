use std::time::Duration;

use smithay::backend::renderer::element::RenderElementStates;
use smithay::desktop::utils::{
    OutputPresentationFeedback, send_frames_surface_tree, surface_primary_scanout_output,
    take_presentation_feedback_surface_tree, update_surface_primary_scanout_output,
    with_surfaces_surface_tree,
};
use smithay::output::Output;
use smithay::reexports::wayland_protocols::wp::presentation_time::server::wp_presentation_feedback::Kind;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Monotonic;
use smithay::wayland::presentation::Refresh;

use crate::compositor_state::HeadlessState;

const NANOSECONDS_PER_MILLIHERTZ_SECOND: u64 = 1_000_000_000_000;

impl HeadlessState {
    pub(crate) fn send_frame_feedback(&mut self, states: &RenderElementStates) {
        if self.session_paused {
            return;
        }
        if let Some(output) = self.outputs.primary_output().cloned() {
            let time = Duration::from(self.clock.now());
            let mut feedback = OutputPresentationFeedback::new(&output);
            let cursor_surface = self.cursor.surface();
            self.windows
                .placed_top_to_bottom()
                .map(|(surface, _)| surface)
                .chain(cursor_surface)
                .for_each(|surface| deliver(&surface, (&output, time, states), &mut feedback));
            feedback.presented::<_, Monotonic>(
                self.clock.now(),
                refresh_of(&output),
                0,
                Kind::empty(),
            );
            self.open_timings.log_presented(states);
        }
        let _ = self.display.flush_clients();
    }
}

fn deliver(
    surface: &WlSurface,
    (output, time, states): (&Output, Duration, &RenderElementStates),
    feedback: &mut OutputPresentationFeedback,
) {
    with_surfaces_surface_tree(surface, |tree_surface, data| {
        update_surface_primary_scanout_output(
            tree_surface,
            output,
            data,
            None,
            states,
            |current, _, _, _| current,
        );
    });
    let always = |_: &WlSurface, _: &_| Some(output.clone());
    send_frames_surface_tree(surface, output, time, None, always);
    take_presentation_feedback_surface_tree(
        surface,
        feedback,
        surface_primary_scanout_output,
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
