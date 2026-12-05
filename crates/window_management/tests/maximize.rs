use openlde_window_management::{
    Rectangle, WindowIdentifier, WindowList, WindowRecord, WindowState,
};

fn placed_window() -> (WindowList, WindowIdentifier, Rectangle) {
    let identifier = WindowIdentifier::new(1);
    let floating = Rectangle::builder()
        .x(105)
        .y(80)
        .width(700)
        .height(550)
        .build();
    let mut windows = WindowList::default();
    windows.add(
        WindowRecord::builder()
            .identifier(identifier)
            .title("Terminal")
            .application_identifier("org.openlde.Geometry")
            .build(),
    );
    windows.set_geometry(identifier, floating);
    (windows, identifier, floating)
}

#[test]
fn maximized_window_fills_usable_area() {
    let (mut windows, identifier, _) = placed_window();
    let area = Rectangle::builder()
        .x(-25)
        .y(10)
        .width(1280)
        .height(730)
        .build();

    assert_eq!(windows.maximize(identifier, area), Some(area));
    assert_eq!(windows.geometry(identifier), Some(area));
    assert_eq!(
        windows.topmost().map(|record| record.state),
        Some(WindowState::Maximized)
    );
}

#[test]
fn restore_returns_previous_geometry() {
    let (mut windows, identifier, floating) = placed_window();
    let first_area = Rectangle::builder()
        .x(0)
        .y(0)
        .width(1920)
        .height(1018)
        .build();
    let second_area = Rectangle::builder()
        .x(1920)
        .y(0)
        .width(1440)
        .height(838)
        .build();
    let configured = Rectangle::builder()
        .x(1922)
        .y(2)
        .width(1436)
        .height(834)
        .build();

    windows.maximize(identifier, first_area);
    windows.maximize(identifier, second_area);
    windows.set_geometry(identifier, configured);
    assert_eq!(windows.restore(identifier), Some(floating));
    assert_eq!(windows.geometry(identifier), Some(floating));
    assert_eq!(
        windows.topmost().map(|record| record.state),
        Some(WindowState::Normal)
    );
    assert_eq!(windows.restore(identifier), None);
}
