use std::iter::repeat_with;

use openlde_end_to_end_testing::{ResizeEdge, TestWindow};

use crate::resize_support::{CONTENT, settle};
use crate::title_bar_actions_support::{DRAG_DOWN, TitleBarDesktop, frame_of};
use crate::unanswered::TITLE;
use crate::unplugged::{drag_padded_right_edge, open_client_decorated, start_resize};

const WIDER_THAN_DESKTOP: u32 = 1950;
const STEPS: i32 = 2;
const MOST_ANSWERS: usize = 8;

type Committed = (Option<i32>, (i32, i32));

pub const STEP_TRAVEL: i32 = 500;
const ONTO_SECONDARY: i32 = 600;

pub fn drag_right_edge_in_steps(desktop: &mut TitleBarDesktop) -> Option<TestWindow> {
    let window = open_client_decorated(desktop, CONTENT.0.cast_unsigned())?;
    let press = start_resize(desktop, (&window, ResizeEdge::Right))?;
    (1..=STEPS).try_for_each(|step| {
        desktop
            .move_pointer((press.0 + step * STEP_TRAVEL, press.1))
            .ok()?;
        settle(desktop)
    })?;
    desktop
        .release_at((press.0 + STEPS * STEP_TRAVEL, press.1))
        .ok()?;
    settle(desktop)?;
    Some(window)
}

pub fn open_wide_padded_window(desktop: &mut TitleBarDesktop) -> Option<TestWindow> {
    open_client_decorated(desktop, WIDER_THAN_DESKTOP)
}

pub fn drag_bottom_edge(
    desktop: &mut TitleBarDesktop,
    window: &TestWindow,
    travel: i32,
) -> Option<()> {
    let press = start_resize(desktop, (window, ResizeEdge::Bottom))?;
    desktop.move_pointer((press.0, press.1 + travel)).ok()?;
    desktop.release_at((press.0, press.1 + travel)).ok()?;
    settle(desktop)
}

pub fn answered_frame_widths(
    desktop: &mut TitleBarDesktop,
    window: &TestWindow,
    shortfall: (i32, i32),
) -> Vec<Committed> {
    repeat_with(|| {
        desktop
            .client
            .answer_held_configure(window, shortfall)
            .ok()
            .map(|size| {
                (
                    frame_of(&desktop.running, TITLE).map(|frame| frame.width),
                    size,
                )
            })
    })
    .map_while(|width| width)
    .take(MOST_ANSWERS)
    .collect()
}

pub fn drag_right_then_bottom_edge(desktop: &mut TitleBarDesktop) -> Option<TestWindow> {
    let window = drag_padded_right_edge(desktop, ONTO_SECONDARY)?;
    drag_bottom_edge(desktop, &window, DRAG_DOWN)?;
    Some(window)
}
