use bon::Builder;
use wayland_client::WEnum;
use wayland_client::protocol::wl_pointer::{Axis, ButtonState, Event, WlPointer};

use crate::pointer_event::PointerEvent;
use crate::surface_logs::SurfaceLogs;

#[derive(Builder, Debug, Default)]
pub(crate) struct PointerEvents {
    pointer: Option<WlPointer>,
    #[builder(default)]
    logs: SurfaceLogs<PointerEvent>,
    scrolled: Option<(f64, f64)>,
}

impl PointerEvents {
    pub(crate) fn logs_mutable(&mut self) -> &mut SurfaceLogs<PointerEvent> {
        &mut self.logs
    }

    pub(crate) fn take_pointer(&mut self, create: impl FnOnce() -> WlPointer) {
        self.pointer.get_or_insert_with(create);
    }

    pub(crate) fn release(&self) {
        if let Some(pointer) = &self.pointer {
            pointer.release();
        }
    }

    pub(crate) fn apply(&mut self, event: Event) {
        match event {
            Event::Enter {
                surface,
                surface_x: x,
                surface_y: y,
                ..
            } => {
                self.logs.enter(&surface);
                self.logs.record(PointerEvent::Enter { x, y });
            }
            Event::Leave { .. } => {
                self.logs.record(PointerEvent::Leave);
                self.logs.leave();
            }
            Event::Motion {
                surface_x: x,
                surface_y: y,
                ..
            } => self.logs.record(PointerEvent::Motion { x, y }),
            Event::Button { button, state, .. } => {
                let pressed = state == WEnum::Value(ButtonState::Pressed);
                self.logs.record(PointerEvent::Button { button, pressed });
            }
            Event::Axis { axis, value, .. } => self.accumulate(axis, value),
            Event::Frame => self.finish_scroll(),
            _ => {}
        }
    }

    fn accumulate(&mut self, axis: WEnum<Axis>, value: f64) {
        let (horizontal, vertical) = self.scrolled.get_or_insert((0.0, 0.0));
        match axis {
            WEnum::Value(Axis::HorizontalScroll) => *horizontal += value,
            WEnum::Value(Axis::VerticalScroll) => *vertical += value,
            _ => {}
        }
    }

    fn finish_scroll(&mut self) {
        if let Some((horizontal, vertical)) = self.scrolled.take() {
            self.logs.record(PointerEvent::Axis {
                horizontal,
                vertical,
            });
        }
    }
}
