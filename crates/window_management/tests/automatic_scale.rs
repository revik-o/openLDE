use openlde_window_management::automatic_scale;

type Case = (u32, u32, f64);

const COMMON_RESOLUTIONS: [Case; 8] = [
    (1920, 1080, 1.0),
    (2560, 1440, 1.25),
    (2880, 1620, 1.5),
    (3840, 2160, 2.0),
    (3440, 1440, 1.25),
    (1366, 768, 1.0),
    (1280, 720, 1.0),
    (7680, 4320, 3.0),
];
const PORTRAIT_RESOLUTIONS: [Case; 4] = [
    (1080, 1920, 1.0),
    (1620, 2880, 1.5),
    (2160, 3840, 2.0),
    (1440, 3440, 1.25),
];

fn scaled<const COUNT: usize>(cases: [Case; COUNT]) -> [Case; COUNT] {
    cases.map(|(width, height, _)| (width, height, automatic_scale(width, height)))
}

#[test]
fn common_resolutions_get_their_scale() {
    assert_eq!(
        scaled(COMMON_RESOLUTIONS),
        COMMON_RESOLUTIONS,
        "each (width, height) must get the scale of ADR-0043"
    );
}

#[test]
fn portrait_screens_use_the_same_rule() {
    assert_eq!(
        scaled(PORTRAIT_RESOLUTIONS),
        PORTRAIT_RESOLUTIONS,
        "a rotated panel must get the same scale as an upright one"
    );
}
