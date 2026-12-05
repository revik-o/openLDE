use openlde_window_management::{Placement, Rectangle, Size};
use proptest::collection::vec as sequence;
use proptest::prelude::*;

fn rectangle((x, y): (i32, i32), (width, height): (i32, i32)) -> Rectangle {
    Rectangle::builder()
        .x(x)
        .y(y)
        .width(width)
        .height(height)
        .build()
}

#[test]
fn first_window_is_centred() {
    let area = rectangle((100, 50), (1920, 1018));
    let placement = Placement::builder()
        .usable_area(area)
        .cascade_step(32)
        .build();
    let actual = placement.place(Size::new(800, 600), &[]);
    assert_eq!(
        actual,
        rectangle((660, 259), (800, 600)),
        "first window must be centred in the usable area"
    );
}

#[test]
fn occupied_centred_positions_cascade_down_and_right() {
    let area = rectangle((100, 50), (800, 600));
    let placement = Placement::builder()
        .usable_area(area)
        .cascade_step(32)
        .build();
    let existing = [
        rectangle((400, 250), (10, 10)),
        rectangle((432, 282), (20, 20)),
    ];
    let actual = placement.place(Size::new(200, 200), &existing);
    assert_eq!(
        actual,
        rectangle((464, 314), (200, 200)),
        "occupied top-left corners must advance the cascade"
    );
}

#[test]
fn cascade_wraps_to_the_usable_area_origin() {
    let area = rectangle((100, 50), (300, 200));
    let placement = Placement::builder()
        .usable_area(area)
        .cascade_step(32)
        .build();
    let existing = [rectangle((125, 75), (250, 150))];
    let actual = placement.place(Size::new(250, 150), &existing);
    assert_eq!(
        actual,
        rectangle((100, 50), (250, 150)),
        "a cascade step outside the usable area must wrap to its origin"
    );
}

proptest! {
    #[test]
    fn cascaded_windows_stay_inside_the_usable_area(
        (area_x, area_y) in (-1000_i32..1000, -1000_i32..1000),
        (area_width, area_height) in (1_i32..1000, 1_i32..1000),
        (requested_width, requested_height) in (1_i32..2000, 1_i32..2000),
        existing_count in 0_usize..=50,
    ) {
        let area = rectangle((area_x, area_y), (area_width, area_height));
        let placement = Placement::builder().usable_area(area).cascade_step(32).build();
        let size = Size::new(requested_width, requested_height);
        let geometries = (0..=existing_count).fold(Vec::new(), |mut geometries, _| {
            geometries.push(placement.place(size, &geometries));
            geometries
        });
        for actual in geometries {
            prop_assert_eq!(actual.width, requested_width.min(area_width), "window width must be shrunk to fit the usable area");
            prop_assert_eq!(actual.height, requested_height.min(area_height), "window height must be shrunk to fit the usable area");
            prop_assert!(actual.x >= area_x && actual.y >= area_y, "window must start inside the usable area");
            prop_assert!(actual.x + actual.width <= area_x + area_width && actual.y + actual.height <= area_y + area_height, "window must end inside the usable area");
        }
    }

    #[test]
    fn cascade_wraps_and_continues_after_all_positions_are_occupied(
        (area_x, area_y) in (-1000_i32..1000, -1000_i32..1000),
        (area_width, area_height) in (161_i32..1000, 161_i32..1000),
        existing_count in 9_usize..=50,
    ) {
        let area = rectangle((area_x, area_y), (area_width, area_height));
        let placement = Placement::builder().usable_area(area).cascade_step(32).build();
        let size = Size::new(area_width - 160, area_height - 160);
        let geometries = (0..=existing_count).fold(Vec::new(), |mut geometries, _| {
            geometries.push(placement.place(size, &geometries));
            geometries
        });
        for (position, actual) in geometries.into_iter().enumerate() {
            let offsets = [80, 112, 144, 0, 32, 64, 96, 128, 160];
            let offset = actual.x - area_x;
            prop_assert_eq!(actual.y - area_y, offset, "cascade must move equally on both axes");
            prop_assert!(offsets.contains(&offset), "exhausted cascade must stay on a valid position");
            if let Some(expected) = offsets.get(position) {
                prop_assert_eq!(offset, *expected, "cascade must advance and wrap before exhaustion");
            }
        }
    }

    #[test]
    fn placement_with_arbitrary_existing_windows_stays_inside_the_usable_area(
        (area_x, area_y) in (-1000_i32..1000, -1000_i32..1000),
        (area_width, area_height) in (1_i32..1000, 1_i32..1000),
        (requested_width, requested_height) in (1_i32..2000, 1_i32..2000),
        existing in sequence(((-3000_i32..3000, -3000_i32..3000), (1_i32..3000, 1_i32..3000)), 0..=50),
    ) {
        let area = rectangle((area_x, area_y), (area_width, area_height));
        let placement = Placement::builder().usable_area(area).cascade_step(32).build();
        let geometries: Vec<_> = existing.into_iter().map(|(position, size)| rectangle(position, size)).collect();
        let actual = placement.place(Size::new(requested_width, requested_height), &geometries);
        let shrunk = (requested_width.min(area_width), requested_height.min(area_height));
        prop_assert_eq!((actual.width, actual.height), shrunk, "placed window must be shrunk to the usable area");
        let horizontal = area_x..=area_x + area_width - actual.width;
        prop_assert!(horizontal.contains(&actual.x), "placed window must lie inside the usable area horizontally");
        let vertical = area_y..=area_y + area_height - actual.height;
        prop_assert!(vertical.contains(&actual.y), "placed window must lie inside the usable area vertically");
    }
}
