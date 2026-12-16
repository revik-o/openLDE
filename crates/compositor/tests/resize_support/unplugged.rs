use openlde_end_to_end_testing::{
    Colour, DecorationPreference, ResizeEdge, TestWindow, WindowRequest,
};
use openlde_window_management::OutputIdentifier;

use crate::records::output;
use crate::resize_support::{CONTENT, settle};
use crate::title_bar_actions_support::{TitleBarDesktop, content_point, frame_of};
use crate::unanswered::{TITLE, drag_right_edge_of, drag_title_bar_by};

pub const REMAINING_WIDTH: i32 = 640;
pub const OUTPUT_LEFT: i32 = 0;
pub const PADDING: i32 = 30;
pub const SHRINK: i32 = 50;
const ONTO_REMOVED: i32 = 600;
const REMOVED_OUTPUT: (u32, u32) = (1280, 800);
pub const REMOVED_IDENTIFIER: u64 = 2;
const DEFAULT_IDENTIFIER: u64 = 0;
const REMAINING_OUTPUT: (u32, u32) = (640, 480);
const REMAINING_IDENTIFIER: u64 = 1;

pub fn connect_removable_output(desktop: &TitleBarDesktop) -> Option<()> {
    desktop
        .running
        .connect_output(output(REMAINING_IDENTIFIER, REMAINING_OUTPUT))
        .ok()?;
    desktop
        .running
        .disconnect_output(OutputIdentifier::new(DEFAULT_IDENTIFIER))
        .ok()?;
    desktop
        .running
        .connect_output(output(REMOVED_IDENTIFIER, REMOVED_OUTPUT))
        .ok()
}

pub fn disconnect_removable_output(desktop: &TitleBarDesktop) -> Option<()> {
    desktop
        .running
        .disconnect_output(OutputIdentifier::new(REMOVED_IDENTIFIER))
        .ok()
}

pub fn open_client_decorated(desktop: &mut TitleBarDesktop, width: u32) -> Option<TestWindow> {
    let request = WindowRequest::builder()
        .title(TITLE)
        .application_identifier("org.openlde.PaddedResize")
        .width(width)
        .height(CONTENT.1.cast_unsigned())
        .colour(Colour::opaque(90, 60, 30))
        .decoration(DecorationPreference::ClientSide)
        .build();
    desktop.client.open_window(&request).ok()
}

pub fn start_resize(
    desktop: &mut TitleBarDesktop,
    (window, edge): (&TestWindow, ResizeEdge),
) -> Option<(i32, i32)> {
    let press = content_point(frame_of(&desktop.running, TITLE)?);
    settle(desktop)?;
    window.hold_configures();
    let serial = desktop.hold_at(window, press)?;
    desktop.client.request_resize((window, serial), edge).ok()?;
    Some(press)
}

pub fn drag_padded_right_edge(desktop: &mut TitleBarDesktop, travel: i32) -> Option<TestWindow> {
    let window = open_client_decorated(desktop, CONTENT.0.cast_unsigned())?;
    let press = start_resize(desktop, (&window, ResizeEdge::Right))?;
    desktop.move_pointer((press.0 + travel, press.1)).ok()?;
    desktop.release_at((press.0 + travel, press.1)).ok()?;
    settle(desktop)?;
    Some(window)
}

pub fn shrink_on_removable_output(
    desktop: &mut TitleBarDesktop,
    travel: i32,
) -> Option<TestWindow> {
    let window = desktop.open_window(TITLE).ok()?;
    drag_title_bar_by(desktop, ONTO_REMOVED)?;
    drag_right_edge_of(desktop, window, travel)
}
