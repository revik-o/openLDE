use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::reexports::wayland_server::Display;
use smithay::utils::{Logical, Point};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::output_registry::OutputRegistry;

fn screen(identifier: u64, name: &str, (width, height): (u32, u32)) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(name)
        .pixel_width(width)
        .pixel_height(height)
        .scale(1.0)
        .build()
}

fn side_by_side(display: &Display<HeadlessState>) -> Result<OutputRegistry, CompositorError> {
    let mut registry = OutputRegistry::default();
    [
        screen(1, "LEFT", (1920, 1080)),
        screen(2, "RIGHT", (1280, 720)),
    ]
    .into_iter()
    .try_for_each(|record| registry.connect(&display.handle(), record))?;
    Ok(registry)
}

fn point(x: f64, y: f64) -> Point<f64, Logical> {
    Point::from((x, y))
}

#[test]
fn location_is_clamped_to_the_nearest_output() {
    let display = Display::<HeadlessState>::new().expect("create a display");
    let registry = side_by_side(&display).expect("connect two outputs");

    let clamped = [
        point(100.0, 100.0),
        point(2500.0, 900.0),
        point(-50.0, 10.0),
        point(1921.0, 1000.0),
    ]
    .map(|location| registry.clamp(location));

    assert_eq!(
        clamped,
        [
            Some(point(100.0, 100.0)),
            Some(point(2500.0, 719.0)),
            Some(point(0.0, 10.0)),
            Some(point(1919.0, 1000.0)),
        ],
        "each location must stay or move to the closest point of the closest output"
    );
}

#[test]
fn location_without_outputs_is_not_clamped() {
    let registry = OutputRegistry::default();
    assert_eq!(registry.clamp(point(10.0, 10.0)), None);
}
