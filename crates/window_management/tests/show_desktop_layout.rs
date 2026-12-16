use openlde_window_management::{Rectangle, show_desktop_layout};

mod geometry_support;
mod show_desktop_support;
#[expect(
    dead_code,
    reason = "this test binary uses only a part of the shared swipe helpers"
)]
mod swipe_transition_support;

use geometry_support::rectangle;
use show_desktop_support::{STRIP, TOLERANCE, displacement, output, ray_through, visible_size};
use swipe_transition_support::assert_close;

fn scattered_windows() -> Vec<Rectangle> {
    vec![
        rectangle((1200, 340), (400, 400)),
        rectangle((300, 340), (400, 400)),
        rectangle((760, 100), (400, 300)),
        rectangle((760, 700), (400, 300)),
        rectangle((1300, 100), (400, 300)),
        rectangle((200, 700), (500, 250)),
    ]
}

#[test]
fn each_window_keeps_a_forty_pixel_strip_on_screen() {
    let windows = scattered_windows();

    let moved = show_desktop_layout(output(), &windows, 1.0);

    assert_eq!(moved.len(), windows.len());
    moved.iter().enumerate().for_each(|(index, window)| {
        let (horizontal, vertical) = visible_size(*window, output());
        let narrowest = f64::from(horizontal.min(vertical));
        assert_close(narrowest, f64::from(STRIP), TOLERANCE);
        assert!(
            horizontal > 0 && vertical > 0,
            "window {index} left the screen"
        );
    });
}

#[test]
fn windows_move_along_the_ray_from_the_output_centre() {
    let windows = scattered_windows();

    [0.5, 1.0].into_iter().for_each(|progress| {
        let moved = show_desktop_layout(output(), &windows, progress);
        windows.iter().zip(&moved).for_each(|(before, after)| {
            let (ray_x, ray_y) = ray_through(*before, output());
            let (shift_x, shift_y) = displacement(*before, *after);
            let length = ray_x.hypot(ray_y);
            let along = (shift_x * ray_x + shift_y * ray_y) / length;
            let across = (shift_x * ray_y - shift_y * ray_x) / length;
            assert!(
                along > 1.0,
                "window must move outward at {progress}: {along}"
            );
            assert!(
                across.abs() <= TOLERANCE,
                "window left the ray at {progress}: {across}"
            );
        });
    });
}

#[test]
fn a_centred_window_moves_right() {
    let centred = rectangle((660, 340), (600, 400));

    let moved = show_desktop_layout(output(), &[centred], 1.0);

    let window = moved[0];
    assert_eq!(window.y, centred.y);
    assert_eq!((window.width, window.height), (600, 400));
    assert_eq!(window.x, 1920 - STRIP);
}

#[test]
fn layout_follows_the_vertical_progress() {
    let windows = scattered_windows();
    let full = show_desktop_layout(output(), &windows, 1.0);

    let untouched = show_desktop_layout(output(), &windows, 0.0);
    let halfway = show_desktop_layout(output(), &windows, 0.5);
    let quarter = show_desktop_layout(output(), &windows, 0.25);

    assert_eq!(untouched, windows);
    windows.iter().enumerate().for_each(|(index, before)| {
        let (full_x, full_y) = displacement(*before, full[index]);
        let (half_x, half_y) = displacement(*before, halfway[index]);
        let (quarter_x, quarter_y) = displacement(*before, quarter[index]);
        assert!(
            full_x.abs() + full_y.abs() > 100.0,
            "window {index} did not move"
        );
        assert_close(half_x, full_x / 2.0, TOLERANCE);
        assert_close(half_y, full_y / 2.0, TOLERANCE);
        assert_close(quarter_x, full_x / 4.0, TOLERANCE);
        assert_close(quarter_y, full_y / 4.0, TOLERANCE);
    });
}
