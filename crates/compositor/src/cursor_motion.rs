use std::time::Duration;

use openlde_input::PointerMotion;
use smithay::backend::input::InputTime;
use smithay::reexports::calloop::LoopHandle;

use crate::compositor_state::HeadlessState;
use crate::frame_retry::schedule_after;

const CURSOR_FRAME_INTERVAL: Duration = Duration::from_millis(16);

impl HeadlessState {
    pub(crate) fn follow_pointer_motion(
        &mut self,
        time: InputTime,
        motion: impl FnOnce(&mut Self),
    ) {
        let before = self.pointer_location;
        motion(self);
        if let Some((previous, current)) = before
            .zip(self.pointer_location)
            .filter(|(previous, current)| previous != current)
        {
            let delta = current - previous;
            let motion = PointerMotion::builder()
                .delta_x(delta.x)
                .delta_y(delta.y)
                .time(Duration::from_micros(time.micros()))
                .build();
            self.cursor.enlargement.record(motion);
        }
    }

    pub(crate) fn advance_cursor_to(&mut self, now: Duration) -> bool {
        self.cursor.enlargement.advance(now);
        self.cursor.enlargement.is_changing()
    }

    pub(crate) fn advance_cursor_clock(&mut self) {
        let now = Duration::from(self.clock.now());
        self.advance_cursor_to(now);
    }

    pub(crate) fn schedule_cursor_frame(
        &mut self,
        loop_handle: &LoopHandle<'static, Self>,
        wake: impl Fn() + 'static,
    ) {
        if self.cursor_frame_pending || !self.cursor.enlargement.needs_frames() {
            return;
        }
        self.cursor_frame_pending = true;
        let scheduled = schedule_after(loop_handle, CURSOR_FRAME_INTERVAL, move |state| {
            state.cursor_frame_pending = false;
            wake();
        });
        self.stop_on_failure(scheduled);
    }
}
