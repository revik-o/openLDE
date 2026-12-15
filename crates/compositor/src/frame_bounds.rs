use openlde_window_management::Rectangle;

use crate::xdg_shell_handler::LARGEST_SIDE;

pub(crate) fn inside(window: Rectangle, area: Rectangle) -> Rectangle {
    let place = |position: i32, length: i32, start: i32, available: i32| {
        position
            .min(start.saturating_add(available).saturating_sub(length))
            .max(start)
    };
    Rectangle {
        x: place(window.x, window.width, area.x, area.width),
        y: place(window.y, window.height, area.y, area.height),
        ..window
    }
}

pub(crate) fn overlaps_any(frame: Rectangle, areas: &[Rectangle]) -> bool {
    let shared = |(first, first_length): (i32, i32), (second, second_length): (i32, i32)| {
        first < second.saturating_add(second_length) && second < first.saturating_add(first_length)
    };
    areas.iter().any(|area| {
        shared((frame.x, frame.width), (area.x, area.width))
            && shared((frame.y, frame.height), (area.y, area.height))
    })
}

pub(crate) fn union(first: Rectangle, second: Rectangle) -> Rectangle {
    let left = first.x.min(second.x);
    let top = first.y.min(second.y);
    let right = (first.x + first.width).max(second.x + second.width);
    let bottom = (first.y + first.height).max(second.y + second.height);
    Rectangle::builder()
        .x(left)
        .y(top)
        .width(right - left)
        .height(bottom - top)
        .build()
}

pub(crate) fn framed_height(content_height: i32, title_bar_height: i32) -> i32 {
    content_height
        .saturating_add(title_bar_height)
        .min(LARGEST_SIDE)
}
