use openlde_window_management::{
    OutputIdentifier, OutputLayout, OutputRecord, Rectangle, ReservedEdges,
};
use proptest::collection::vec as output_modes;
use proptest::prelude::{prop_assert, prop_assert_eq, proptest};

fn connect(
    layout: &mut OutputLayout,
    number: u64,
    (width, height, scale): (u32, u32, f64),
) -> OutputIdentifier {
    let identifier = OutputIdentifier::new(number);
    layout.connect(
        OutputRecord::builder()
            .identifier(identifier)
            .name(format!("Output-{number}"))
            .pixel_width(width)
            .pixel_height(height)
            .scale(scale)
            .build(),
    );
    identifier
}

#[test]
fn outputs_are_laid_out_left_to_right() {
    let mut layout = OutputLayout::default();
    let left = connect(&mut layout, 9, (2880, 1800, 1.5));
    let right = connect(&mut layout, 3, (1920, 1080, 1.0));
    let left_geometry = Rectangle::builder()
        .x(0)
        .y(0)
        .width(1920)
        .height(1200)
        .build();
    let right_geometry = Rectangle::builder()
        .x(1920)
        .y(0)
        .width(1920)
        .height(1080)
        .build();

    assert_eq!(layout.logical_geometry(left), Some(left_geometry));
    assert_eq!(layout.logical_geometry(right), Some(right_geometry));
    assert_eq!(layout.output_at(1919.5, 100.0), Some(left));
    assert_eq!(layout.output_at(1920.0, 100.0), Some(right));
    assert_eq!(layout.output_at(1920.0, 1080.0), None);
}

#[test]
fn usable_area_excludes_reserved_edges() {
    let mut layout = OutputLayout::default();
    let identifier = connect(&mut layout, 1, (1280, 800, 1.0));
    let edges = ReservedEdges::builder()
        .left(10)
        .top(24)
        .right(8)
        .bottom(62)
        .build();
    let expected = Rectangle::builder()
        .x(10)
        .y(24)
        .width(1262)
        .height(714)
        .build();

    layout.reserve(identifier, edges);
    assert_eq!(layout.usable_area(identifier), Some(expected));
    assert_eq!(layout.output_at(20.0, 790.0), Some(identifier));
}

#[test]
fn reconnect_preserves_reservations_and_disconnect_closes_the_gap() {
    let mut layout = OutputLayout::default();
    let left = connect(&mut layout, 10, (2000, 1200, 1.5));
    let right = connect(&mut layout, 2, (1000, 700, 1.0));
    layout.reserve(left, ReservedEdges::builder().bottom(50).build());

    assert_eq!(
        layout.logical_geometry(right).map(|rectangle| rectangle.x),
        Some(1333)
    );
    connect(&mut layout, 10, (3000, 1500, 1.5));
    assert_eq!(
        layout.usable_area(left).map(|rectangle| rectangle.height),
        Some(950)
    );
    assert_eq!(
        layout.logical_geometry(right).map(|rectangle| rectangle.x),
        Some(2000)
    );

    let disconnected = layout.disconnect(left).unwrap();
    assert_eq!(disconnected.pixel_width, 3000);
    assert_eq!(layout.logical_geometry(left), None);
    assert_eq!(
        layout.logical_geometry(right).map(|rectangle| rectangle.x),
        Some(0)
    );
}

#[test]
fn invalid_modes_leave_existing_layout_intact() {
    let mut layout = OutputLayout::default();
    let active = connect(&mut layout, 1, (1280, 800, 1.0));
    let expected = Rectangle::builder()
        .x(0)
        .y(0)
        .width(1280)
        .height(800)
        .build();

    connect(&mut layout, 1, (1280, 800, f64::NAN));
    assert_eq!(layout.logical_geometry(active), Some(expected));

    let overflowing = connect(&mut layout, 2, (2_147_483_647, 800, 1.0));
    assert_eq!(layout.logical_geometry(overflowing), None);
    let empty = connect(&mut layout, 3, (1280, 0, 1.0));
    assert_eq!(layout.logical_geometry(empty), None);
}

fn contains(rectangle: Rectangle, (horizontal, vertical): (f64, f64)) -> bool {
    (f64::from(rectangle.x)..f64::from(rectangle.x + rectangle.width)).contains(&horizontal)
        && (f64::from(rectangle.y)..f64::from(rectangle.y + rectangle.height)).contains(&vertical)
}

proptest! {
    #[test]
    fn every_point_maps_to_at_most_one_output(
        modes in output_modes((20_u32..5000, 20_u32..4000, 2_u32..=6), 1..8),
        (horizontal, vertical) in (-100.0_f64..15000.0, -100.0_f64..4000.0)
    ) {
        let mut layout = OutputLayout::default();
        let identifiers: Vec<_> = modes.iter().zip(1_u64..)
            .map(|(&(width, height, scale), identifier)| {
                connect(&mut layout, identifier, (width, height, f64::from(scale) / 2.0))
            })
            .collect();
        let rectangles: Vec<_> = identifiers.into_iter()
            .filter_map(|identifier| layout.logical_geometry(identifier).map(|area| (identifier, area)))
            .collect();
        prop_assert_eq!(rectangles.len(), modes.len());
        let mut matches = rectangles.into_iter()
            .filter(|(_, area)| contains(*area, (horizontal, vertical)));
        let expected = matches.next().map(|(identifier, _)| identifier);
        prop_assert!(matches.next().is_none());
        prop_assert_eq!(layout.output_at(horizontal, vertical), expected);
    }
}
