use std::sync::Mutex;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::WindowIdentifier;
use smithay::input::pointer::GrabStartData;
use smithay::utils::{Logical, Physical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
use crate::corner_mask::{CornerMask, Outline};

const LEFT_BUTTON: u32 = 0x110;
const DOUBLE_CLICK_INTERVAL: Duration = Duration::from_millis(400);
const DOUBLE_CLICK_DISTANCE: f64 = 4.0;

#[derive(Builder, Clone, Copy)]
struct Click {
    window: WindowIdentifier,
    time: Instant,
    location: Point<f64, Logical>,
}

impl Click {
    fn is_followed_by(self, next: Self) -> bool {
        self.window == next.window
            && next.time.duration_since(self.time) <= DOUBLE_CLICK_INTERVAL
            && is_near(next.location, self.location)
    }
}

#[derive(Clone, Copy)]
enum DoubleClick {
    FirstHeld(Click),
    FirstDone(Click),
    SecondHeld(Click),
}

impl DoubleClick {
    fn pressed(earlier: Option<Self>, press: Click) -> Self {
        match earlier {
            Some(Self::FirstDone(first)) if first.is_followed_by(press) => Self::SecondHeld(press),
            _ => Self::FirstHeld(press),
        }
    }

    fn held_at(self) -> Option<Point<f64, Logical>> {
        match self {
            Self::FirstHeld(press) | Self::SecondHeld(press) => Some(press.location),
            Self::FirstDone(_) => None,
        }
    }
}

#[derive(Default)]
struct ClickMemory(Mutex<Option<DoubleClick>>);

pub(crate) fn part_at(
    (bar, rounded): Outline,
    location: Point<f64, Logical>,
    (pixel, scale): (Point<i32, Physical>, f64),
) -> Option<TitleBarPart> {
    if !CornerMask::covering((bar, rounded), scale).covers_below_top_corners(pixel) {
        return None;
    }
    let layout = TitleBarLayout::builder()
        .window_width(bar.width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::DEFAULT))
        .build();
    let inside =
        (location - Point::from((f64::from(bar.x), f64::from(bar.y)))).to_i32_floor::<i32>();
    layout.part_at(inside.x, inside.y)
}

impl HeadlessState {
    pub(crate) fn press_frame(&mut self, (button, serial): (u32, Serial)) {
        let left = button == LEFT_BUTTON;
        self.title_bar_press = self.title_bar_under_pointer().filter(|_| left);
        let press = self.drag_area_press();
        self.change_double_click(|state| {
            *state = press.map(|press| DoubleClick::pressed(*state, press));
        });
        let Some(location) = self.pointer_location.filter(|_| left) else {
            return;
        };
        let start_data = GrabStartData {
            focus: None,
            button,
            location,
        };
        match (press, self.edge_under_pointer()) {
            (Some(Click { window, .. }), _) => {
                if !self.windows.is_maximized(window) {
                    self.start_move((window, start_data), serial);
                }
            }
            (None, Some(target)) => self.start_resize((target, start_data), serial),
            (None, None) => {}
        }
    }

    fn drag_area_press(&self) -> Option<Click> {
        let (window, _) = self
            .title_bar_press
            .filter(|&(_, part)| part == TitleBarPart::DragArea)?;
        let press = Click::builder()
            .window(window)
            .time(Instant::now())
            .location(self.pointer_location?)
            .build();
        Some(press)
    }

    fn change_double_click<Answer>(
        &self,
        change: impl FnOnce(&mut Option<DoubleClick>) -> Answer,
    ) -> Option<Answer> {
        let memory = self
            .seat
            .user_data()
            .get_or_insert_threadsafe(ClickMemory::default);
        memory.0.lock().ok().map(|mut state| change(&mut state))
    }

    pub(crate) fn release_title_bar(&mut self, button: u32) {
        let held = self.change_double_click(Option::take).flatten();
        if button != LEFT_BUTTON {
            return;
        }
        let pressed = self.title_bar_press.take();
        let released = self.title_bar_under_pointer();
        match pressed.filter(|_| pressed == released) {
            Some((window, TitleBarPart::Close)) => self.close_window(Some(window)),
            Some((window, TitleBarPart::Maximize)) => self.toggle_maximized(window),
            Some((_, TitleBarPart::DragArea)) if self.pressed_buttons.is_empty() => {
                held.into_iter().for_each(|held| self.complete_click(held));
            }
            _ => {}
        }
    }

    pub(crate) fn forget_title_bar_press(&mut self) {
        self.title_bar_press = None;
        self.change_double_click(Option::take);
    }

    fn complete_click(&mut self, held: DoubleClick) {
        match held {
            DoubleClick::FirstHeld(first) => {
                self.change_double_click(|state| *state = Some(DoubleClick::FirstDone(first)));
            }
            DoubleClick::SecondHeld(second) => self.toggle_maximized(second.window),
            DoubleClick::FirstDone(_) => {}
        }
    }

    pub(crate) fn close_window(&self, window: Option<WindowIdentifier>) {
        window
            .and_then(|window| self.windows.toplevel(window))
            .into_iter()
            .for_each(ToplevelSurface::send_close);
    }

    fn forget_press_once_dragged(&self) {
        let Some(location) = self.pointer_location else {
            return;
        };
        self.change_double_click(|state| {
            state.take_if(|held| {
                held.held_at()
                    .is_some_and(|pressed| !is_near(location, pressed))
            });
        });
    }

    pub(crate) fn follow_title_bar_hover(&mut self) {
        self.forget_press_once_dragged();
        let hovered = self
            .title_bar_under_pointer()
            .filter(|(_, part)| *part != TitleBarPart::DragArea);
        if hovered != self.title_bar_hover {
            self.title_bar_hover = hovered;
            self.refresh_title_bars(None);
        }
    }
}

fn is_near(location: Point<f64, Logical>, pressed: Point<f64, Logical>) -> bool {
    let travelled = location - pressed;
    travelled.x.hypot(travelled.y) <= DOUBLE_CLICK_DISTANCE
}
