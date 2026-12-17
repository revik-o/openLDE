use openlde_window_management::{OutputLayout, WindowIdentifier};
use smithay::backend::input::{ButtonState, InputTime};
use smithay::desktop::WindowSurfaceType;
use smithay::desktop::utils::under_from_surface_tree;
use smithay::input::pointer::{AxisFrame, ButtonEvent, MotionEvent, PointerHandle};
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Physical, Point, SERIAL_COUNTER};

use crate::compositor_state::HeadlessState;
use crate::corner_mask::{CornerMask, Outline};
use crate::popup_placement::PlacedSurface;
use crate::resize_edges::ResizeEdges;
use crate::resize_grab::ResizeTarget;
use crate::title_bar_actions::part_at;
use crate::window_layer::WindowLayer;
use crate::window_registry::{TitleBarTarget, covers_point};

pub(crate) type Focus = (WlSurface, Point<f64, Logical>);
type ScaledPixel = (Point<i32, Physical>, f64);

enum Hit {
    Surface(Focus),
    TitleBar(TitleBarTarget),
    Edge(ResizeTarget),
    Fill(WindowIdentifier),
}

impl Hit {
    fn surface(self) -> Option<Focus> {
        match self {
            Self::Surface(focus) => Some(focus),
            Self::TitleBar(_) | Self::Edge(_) | Self::Fill(_) => None,
        }
    }

    fn title_bar(self) -> Option<TitleBarTarget> {
        match self {
            Self::Surface(_) | Self::Edge(_) | Self::Fill(_) => None,
            Self::TitleBar(target) => Some(target),
        }
    }

    fn frame_window(self) -> Option<WindowIdentifier> {
        match self {
            Self::Surface(_) => None,
            Self::TitleBar((window, _)) | Self::Edge((window, _)) | Self::Fill(window) => {
                Some(window)
            }
        }
    }
}

impl HeadlessState {
    pub(crate) fn move_pointer(&mut self, location: Point<f64, Logical>, time: InputTime) {
        self.pointer_location = Some(location);
        let focus = self.surface_under(location);
        if self.pressed_buttons.is_empty() {
            self.pointer_focus.clone_from(&focus);
        }
        let event = MotionEvent {
            location,
            serial: SERIAL_COUNTER.next_serial(),
            time,
        };
        self.with_pointer(|state, pointer| pointer.motion(state, focus, &event));
        self.follow_hover();
    }

    pub(crate) fn centre_pointer(&mut self) {
        let centre = self
            .outputs
            .primary_area(OutputLayout::logical_geometry)
            .map(|area| {
                Point::from((
                    f64::from(area.x) + f64::from(area.width) / 2.0,
                    f64::from(area.y) + f64::from(area.height) / 2.0,
                ))
            });
        self.pointer_location = self.pointer_location.or(centre);
    }

    pub(crate) fn move_pointer_by(&mut self, delta: Point<f64, Logical>, time: InputTime) {
        let start = self.pointer_location.unwrap_or_default();
        if let Some(location) = self.outputs.clamp(start + delta) {
            self.move_pointer(location, time);
        }
    }

    pub(crate) fn send_button(&mut self, (button, state): (u32, ButtonState), time: InputTime) {
        let serial = SERIAL_COUNTER.next_serial();
        match state {
            ButtonState::Pressed => self.pressed_buttons.insert(button, serial),
            ButtonState::Released => self.pressed_buttons.remove(&button),
        };
        if state == ButtonState::Pressed && self.focus_is_outside_popup_grab() {
            self.leave_pointer_focus();
        } else if state == ButtonState::Pressed && !self.pointer_is_grabbed() {
            self.focus_window_under_pointer();
            self.press_frame((button, serial));
        }
        let starts_click = state == ButtonState::Pressed && !self.pointer_is_grabbed();
        let event = ButtonEvent {
            serial,
            time,
            button,
            state,
        };
        self.dispatch_button(&event);
        if starts_click {
            self.follow_pressed_surface(serial);
        }
        if state == ButtonState::Released {
            self.release_title_bar(button);
        }
        if let Some(location) = self
            .pointer_location
            .filter(|_| self.pressed_buttons.is_empty())
        {
            self.move_pointer(location, time);
        } else {
            self.follow_hover();
        }
    }

    fn dispatch_button(&mut self, event: &ButtonEvent) {
        let holder = self.pointer_client();
        self.with_pointer(|compositor, pointer| pointer.button(compositor, event));
        match event.state {
            ButtonState::Pressed => {
                let receiver = self.pointer_client();
                self.recent_press
                    .note_press((event.serial, Some(event.button)), receiver);
            }
            ButtonState::Released => self
                .recent_press
                .note_release((event.serial, event.button), holder),
        }
    }

    fn pointer_client(&self) -> Option<ClientId> {
        self.seat
            .get_pointer()
            .and_then(|pointer| pointer.current_focus())
            .and_then(|surface| surface.client())
            .map(|client| client.id())
    }

    fn pointer_is_grabbed(&self) -> bool {
        self.seat
            .get_pointer()
            .is_some_and(|pointer| pointer.is_grabbed())
    }

    fn focus_window_under_pointer(&mut self) {
        let on_frame = self.hit_under_pointer().and_then(Hit::frame_window);
        let clicked = self
            .pointer_focus
            .as_ref()
            .and_then(|(surface, _)| self.windows.identifier_of_tree(surface))
            .or(on_frame);
        if clicked.is_some_and(|identifier| self.windows.focus(identifier)) {
            self.synchronize_keyboard_focus();
            self.refresh_title_bars(None);
        }
    }

    pub(crate) fn send_axis(&mut self, frame: AxisFrame) {
        self.with_pointer(|state, pointer| pointer.axis(state, frame));
    }

    pub(crate) fn release_buttons(&mut self) {
        self.forget_title_bar_press();
        self.pressed_buttons.clone().into_keys().for_each(|button| {
            self.send_button((button, ButtonState::Released), InputTime::now());
        });
    }

    pub(crate) fn clear_pointer_focus(&mut self) {
        self.release_buttons();
        self.leave_pointer_focus();
    }

    pub(crate) fn leave_pointer_focus(&mut self) {
        self.pointer_focus = None;
        self.with_pointer(|state, pointer| {
            let event = MotionEvent {
                location: pointer.current_location(),
                serial: SERIAL_COUNTER.next_serial(),
                time: InputTime::now(),
            };
            pointer.motion(state, None, &event);
        });
    }

    pub(crate) fn refresh_pointer_focus(&mut self) {
        let Some(location) = self.pointer_location else {
            return;
        };
        if self.pressed_buttons.is_empty() && self.surface_under(location) != self.pointer_focus {
            self.move_pointer(location, InputTime::now());
        } else {
            self.follow_hover();
        }
    }

    fn follow_hover(&mut self) {
        self.follow_title_bar_hover();
        let grabbed = self.pointer_is_grabbed();
        if self.pressed_buttons.is_empty() || !grabbed {
            let icon = self
                .edge_under_pointer()
                .filter(|_| !grabbed)
                .map(|(_, edges)| edges.cursor());
            self.cursor.show_resize(icon);
        }
    }

    pub(crate) fn edge_under_pointer(&self) -> Option<ResizeTarget> {
        match self.hit_under_pointer()? {
            Hit::Edge(target) => Some(target),
            Hit::Surface(_) | Hit::TitleBar(_) | Hit::Fill(_) => None,
        }
    }

    fn hit_under_pointer(&self) -> Option<Hit> {
        self.pointer_location
            .and_then(|location| self.hit_at(location))
    }

    pub(crate) fn title_bar_under_pointer(&self) -> Option<TitleBarTarget> {
        self.hit_under_pointer().and_then(Hit::title_bar)
    }

    fn surface_under(&self, location: Point<f64, Logical>) -> Option<Focus> {
        self.hit_at(location).and_then(Hit::surface)
    }

    fn hit_at(&self, location: Point<f64, Logical>) -> Option<Hit> {
        let scale = self.outputs.scale_at(location.x, location.y)?;
        let pixel = location.to_physical(scale).to_i32_floor::<i32>();
        self.windows
            .layers_top_to_bottom()
            .find_map(|layer| match layer {
                WindowLayer::Surface(placed, content) => content
                    .is_none_or(|content| {
                        CornerMask::covering(content, scale).covers_above_bottom_corners(pixel)
                    })
                    .then(|| surface_hit(&placed, location))
                    .flatten(),
                WindowLayer::Fullscreen(placed, frame) => covers_point(frame, location)
                    .then(|| surface_hit(&placed, location))
                    .flatten(),
                WindowLayer::TitleBar(identifier, bar) => {
                    self.frame_hit((identifier, bar), (location, (pixel, scale)))
                }
                WindowLayer::Backdrop(identifier, frame) => {
                    covers_point(frame, location).then_some(Hit::Fill(identifier))
                }
                WindowLayer::Shadow { .. } => None,
            })
    }

    fn frame_hit(
        &self,
        (identifier, bar): (WindowIdentifier, Outline),
        (location, pixel): (Point<f64, Logical>, ScaledPixel),
    ) -> Option<Hit> {
        let part = part_at(bar, location, pixel);
        self.windows
            .resizable_frame(identifier)
            .and_then(|frame| ResizeEdges::around(frame, location, part.is_some()))
            .map(|edges| Hit::Edge((identifier, edges)))
            .or_else(|| part.map(|part| Hit::TitleBar((identifier, part))))
    }

    fn with_pointer(&mut self, send: impl FnOnce(&mut Self, &PointerHandle<Self>)) {
        let Some(pointer) = self.seat.get_pointer() else {
            return;
        };
        send(self, &pointer);
        pointer.frame(self);
    }
}

fn surface_hit((surface, origin): &PlacedSurface, location: Point<f64, Logical>) -> Option<Hit> {
    under_from_surface_tree(surface, location, *origin, WindowSurfaceType::ALL)
        .map(|(surface, origin)| Hit::Surface((surface, origin.to_f64())))
}
