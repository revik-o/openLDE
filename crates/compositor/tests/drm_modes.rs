use openlde_compositor::{ConnectorMode, preferred_mode};

fn mode(size: (u32, u32), refresh_millihertz: u32, preferred: bool) -> ConnectorMode {
    ConnectorMode::builder()
        .width(size.0)
        .height(size.1)
        .refresh_millihertz(refresh_millihertz)
        .preferred(preferred)
        .build()
}

#[test]
fn preferred_mode_is_chosen_from_connector_modes() {
    let flagged = mode((1280, 800), 60_000, true);
    let flagged_among_larger = [
        mode((3840, 2160), 60_000, false),
        flagged,
        mode((1920, 1080), 144_000, false),
    ];
    assert_eq!(preferred_mode(&flagged_among_larger), Some(flagged));

    let largest = mode((2560, 1440), 60_000, false);
    let without_flag = [
        mode((1920, 1080), 144_000, false),
        largest,
        mode((1280, 720), 60_000, false),
    ];
    assert_eq!(preferred_mode(&without_flag), Some(largest));

    let fastest = mode((1920, 1080), 144_000, false);
    let equal_areas = [
        mode((1920, 1080), 60_000, false),
        fastest,
        mode((1920, 1080), 120_000, false),
    ];
    assert_eq!(preferred_mode(&equal_areas), Some(fastest));

    assert_eq!(preferred_mode(&[]), None);
}
