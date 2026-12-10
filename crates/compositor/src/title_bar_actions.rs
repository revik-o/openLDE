use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::input::pointer::GrabStartData;
use smithay::utils::{Logical, Point, Serial};
use smithay::wayland::shell::xdg::ToplevelSurface;

use crate::compositor_state::HeadlessState;
use crate::corner_mask::CornerMask;

const LEFT_BUTTON: u32 = 0x110;

pub(crate) fn part_at(
    bar: Rectangle,
    (location, scale): (Point<f64, Logical>, f64),
) -> Option<TitleBarPart> {
    let pixel = location.to_physical(scale).to_i32_floor::<i32>();
    if !CornerMask::covering(bar, scale).covers_below_top_corners(pixel) {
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
    pub(crate) fn press_title_bar(&mut self, (button, serial): (u32, Serial)) {
        self.title_bar_press = self
            .title_bar_under_pointer()
            .filter(|_| button == LEFT_BUTTON);
        let (Some((window, TitleBarPart::DragArea)), Some(location)) =
            (self.title_bar_press, self.pointer_location)
        else {
            return;
        };
        let start_data = GrabStartData {
            focus: None,
            button,
            location,
        };
        self.start_move((window, start_data), serial);
    }

    pub(crate) fn release_title_bar(&mut self, button: u32) {
        if button != LEFT_BUTTON {
            return;
        }
        let pressed = self
            .title_bar_press
            .take()
            .filter(|(_, part)| *part == TitleBarPart::Close);
        let released = self.title_bar_under_pointer();
        let clicked = pressed
            .filter(|_| pressed == released)
            .map(|(window, _)| window);
        self.close_window(clicked);
    }

    pub(crate) fn close_window(&self, window: Option<WindowIdentifier>) {
        window
            .and_then(|window| self.windows.toplevel(window))
            .into_iter()
            .for_each(ToplevelSurface::send_close);
    }

    pub(crate) fn follow_title_bar_hover(&mut self) {
        let hovered = self
            .title_bar_under_pointer()
            .filter(|(_, part)| *part != TitleBarPart::DragArea);
        if hovered != self.title_bar_hover {
            self.title_bar_hover = hovered;
            self.refresh_title_bars(None);
        }
    }
}
