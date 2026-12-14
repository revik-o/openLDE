mod geometry_support;
mod placed_support;
mod support;

use geometry_support::rectangle;
use openlde_window_management::{
    OutputRemoval, OutputReturn, Rectangle, WindowIdentifier, WindowList, WindowState,
};
use placed_support::list_with_geometries;
use support::stacked_identifiers;

const EXTERNAL: &str = "DP-1";

fn external_area() -> Rectangle {
    rectangle((1920, 0), (1920, 1080))
}

fn unplug_external(list: &mut WindowList, destination: Rectangle) {
    let change = OutputRemoval::builder()
        .removed(external_area())
        .destination(destination)
        .removed_output(EXTERNAL.to_owned())
        .build();
    list.follow_output_removal(change);
}

fn plug_in(
    list: &mut WindowList,
    output: &str,
    (area, usable_area): (Rectangle, Rectangle),
) -> Vec<(WindowIdentifier, Rectangle)> {
    let change = OutputReturn::builder()
        .output(output.to_owned())
        .area(area)
        .usable_area(usable_area)
        .build();
    list.follow_output_return(change)
}

#[test]
fn a_floating_window_returns_to_its_old_offset() {
    let staying = rectangle((40, 60), (500, 300));
    let mut list = list_with_geometries(&[staying, rectangle((2020, 100), (600, 400))]);
    unplug_external(&mut list, rectangle((0, 0), (1920, 1080)));
    let returned = rectangle((3200, 0), (1920, 1080));

    let moved = plug_in(&mut list, EXTERNAL, (returned, returned));

    let window = WindowIdentifier::new(2);
    let expected = rectangle((3300, 100), (600, 400));
    assert_eq!(
        (moved, list.geometry(window)),
        (vec![(window, expected)], Some(expected)),
        "only the displaced window returns, at its old offset from the output's new origin"
    );
    assert_eq!(
        list.geometry(WindowIdentifier::new(1)),
        Some(staying),
        "a window that was never on the output stays"
    );
    assert_eq!(
        stacked_identifiers(&list),
        vec![WindowIdentifier::new(1), window],
        "returning a window must not restack it"
    );
}

#[test]
fn a_maximized_window_returns_maximized() {
    let mut list = list_with_geometries(&[rectangle((2020, 100), (600, 400))]);
    let window = WindowIdentifier::new(1);
    list.maximize(window, rectangle((1920, 24), (1920, 1056)));
    unplug_external(&mut list, rectangle((0, 24), (1280, 696)));
    let area = rectangle((1280, 0), (1920, 1080));
    let usable_area = rectangle((1280, 24), (1920, 1056));

    let moved = plug_in(&mut list, EXTERNAL, (area, usable_area));

    let state = list.bottom_to_top().map(|record| record.state).next();
    assert_eq!(
        (moved, list.geometry(window), state),
        (
            vec![(window, usable_area)],
            Some(usable_area),
            Some(WindowState::Maximized)
        ),
        "the window must be maximized to the returning output's usable area"
    );
    assert_eq!(
        list.restore(window),
        Some(rectangle((1380, 100), (600, 400))),
        "restoring must give the old floating frame on the returning output"
    );
}

#[test]
fn a_forgotten_window_stays() {
    let untouched = rectangle((2020, 100), (600, 400));
    let mut list = list_with_geometries(&[untouched, rectangle((2700, 300), (600, 400))]);
    unplug_external(&mut list, rectangle((0, 0), (1920, 1080)));
    let placed_by_hand = rectangle((200, 200), (600, 400));
    let forgotten = WindowIdentifier::new(2);
    list.set_geometry(forgotten, placed_by_hand);
    list.forget_return_place(forgotten);

    let moved = plug_in(&mut list, EXTERNAL, (external_area(), external_area()));

    assert_eq!(
        (moved, list.geometry(forgotten)),
        (
            vec![(WindowIdentifier::new(1), untouched)],
            Some(placed_by_hand)
        ),
        "the untouched window returns and the one placed by hand stays"
    );
}

#[test]
fn another_output_returning_moves_nothing() {
    let original = rectangle((2020, 100), (600, 400));
    let mut list = list_with_geometries(&[original]);
    unplug_external(&mut list, rectangle((0, 0), (1920, 1080)));
    let areas = (external_area(), external_area());

    let for_another = plug_in(&mut list, "DP-2", areas);
    let for_its_own = plug_in(&mut list, EXTERNAL, areas);

    assert_eq!(
        (for_another, for_its_own),
        (Vec::new(), vec![(WindowIdentifier::new(1), original)]),
        "another output must move nothing and keep the place for the remembered one"
    );
}

#[test]
fn a_narrowed_window_that_would_miss_the_returning_output_is_fitted_inside_it() {
    let remaining = rectangle((0, 0), (1280, 768));
    let second = rectangle((1280, 0), (1024, 1080));
    let mut list = list_with_geometries(&[rectangle((1050, 800), (400, 200))]);
    let window = WindowIdentifier::new(1);
    let removal = OutputRemoval::builder()
        .removed(second)
        .destination(remaining)
        .removed_output(EXTERNAL.to_owned())
        .shifted(vec![(remaining, remaining)])
        .build();
    list.follow_output_removal(removal);
    list.set_geometry(window, rectangle((880, 568), (200, 200)));

    let moved = plug_in(&mut list, EXTERNAL, (second, second));

    let expected = rectangle((1280, 800), (200, 200));
    assert_eq!(
        (moved, list.geometry(window)),
        (vec![(window, expected)], Some(expected)),
        "a frame that would miss the returning output must be fitted inside it at its current size"
    );
}
