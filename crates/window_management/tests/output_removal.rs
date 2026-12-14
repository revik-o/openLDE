mod geometry_support;
mod support;

use geometry_support::rectangle;
use openlde_window_management::{OutputRemoval, Rectangle, WindowIdentifier, WindowList};
use support::{list_with_windows, stacked_identifiers};

fn list_with_geometries(geometries: &[Rectangle]) -> WindowList {
    let numbers: Vec<u64> = (1..).take(geometries.len()).collect();
    let mut list = list_with_windows(&numbers);
    numbers
        .into_iter()
        .zip(geometries)
        .for_each(|(number, &geometry)| {
            list.set_geometry(WindowIdentifier::new(number), geometry);
        });
    list
}

fn removal_of_a_larger_output() -> OutputRemoval {
    OutputRemoval::builder()
        .removed(rectangle((1920, 0), (2560, 1440)))
        .destination(rectangle((0, 24), (1920, 1000)))
        .build()
}

#[test]
fn windows_move_to_the_remaining_output() {
    let staying = rectangle((40, 60), (500, 300));
    let mut list = list_with_geometries(&[staying, rectangle((2020, 100), (600, 400))]);
    let change = OutputRemoval::builder()
        .removed(rectangle((1920, 0), (1920, 1080)))
        .destination(rectangle((0, 0), (1920, 1080)))
        .build();

    let moved = list.follow_output_removal(change);

    let expected = rectangle((100, 100), (600, 400));
    let second = WindowIdentifier::new(2);
    assert_eq!(
        moved,
        vec![(second, expected)],
        "only the window on the removed output moves, keeping its offset"
    );
    assert_eq!(
        (
            list.geometry(WindowIdentifier::new(1)),
            list.geometry(second)
        ),
        (Some(staying), Some(expected)),
        "the list must hold the new geometry and leave the other window alone"
    );
    assert_eq!(
        stacked_identifiers(&list),
        vec![WindowIdentifier::new(1), second],
        "moving a window must not restack it"
    );
}

#[test]
fn a_window_larger_than_the_destination_is_clamped() {
    let mut list = list_with_geometries(&[
        rectangle((2100, 50), (2000, 1200)),
        rectangle((4000, 900), (400, 300)),
    ]);

    list.follow_output_removal(removal_of_a_larger_output());

    assert_eq!(
        list.geometry(WindowIdentifier::new(1)),
        Some(rectangle((0, 24), (2000, 1200))),
        "an oversized window goes to the destination's top left corner"
    );
    assert_eq!(
        list.geometry(WindowIdentifier::new(2)),
        Some(rectangle((1520, 724), (400, 300))),
        "a window that would hang past the destination is pushed wholly inside"
    );
}

#[test]
fn a_maximized_window_fills_the_remaining_output() {
    let mut list = list_with_geometries(&[rectangle((2020, 100), (600, 400))]);
    let window = WindowIdentifier::new(1);
    let removed = rectangle((1920, 0), (1920, 1080));
    let destination = rectangle((0, 0), (1280, 720));
    list.maximize(window, removed);
    let change = OutputRemoval::builder()
        .removed(removed)
        .destination(destination)
        .build();

    let moved = list.follow_output_removal(change);

    assert_eq!(
        (moved, list.geometry(window)),
        (vec![(window, destination)], Some(destination)),
        "the maximized geometry becomes the destination"
    );
    assert_eq!(
        list.restore(window),
        Some(rectangle((100, 100), (600, 400))),
        "restoring must give a geometry inside the destination"
    );
}

#[test]
fn windows_on_an_output_that_shifted_move_with_it() {
    let staying = rectangle((100, 100), (600, 400));
    let mut list = list_with_geometries(&[staying, rectangle((2400, 100), (600, 400))]);
    let change = OutputRemoval::builder()
        .removed(rectangle((1280, 0), (1000, 800)))
        .destination(rectangle((0, 0), (1280, 800)))
        .shifted(vec![(
            rectangle((2280, 0), (1280, 800)),
            rectangle((1280, 0), (1280, 800)),
        )])
        .build();

    let moved = list.follow_output_removal(change);

    let third = WindowIdentifier::new(2);
    let expected = rectangle((1400, 100), (600, 400));
    assert_eq!(
        moved,
        vec![(third, expected)],
        "the window on the third output moves left by the removed width"
    );
    assert_eq!(
        (
            list.geometry(WindowIdentifier::new(1)),
            list.geometry(third)
        ),
        (Some(staying), Some(expected)),
        "the window on the first output stays"
    );
}

#[test]
fn a_window_taller_than_the_destination_keeps_its_horizontal_offset() {
    let mut list = list_with_geometries(&[rectangle((2220, 50), (600, 1200))]);

    list.follow_output_removal(removal_of_a_larger_output());

    assert_eq!(
        list.geometry(WindowIdentifier::new(1)),
        Some(rectangle((300, 24), (600, 1200))),
        "only the axis on which the window is too long starts at the destination's edge"
    );
}
