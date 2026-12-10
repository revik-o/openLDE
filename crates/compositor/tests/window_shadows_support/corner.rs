use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use super::BACKGROUND_COLOUR;

fn from_centre(radius: u16, index: u16) -> f32 {
    (f32::from(radius) - f32::from(index) - 0.5).max(0.0)
}

fn inside_curve(radius: u16) -> impl Iterator<Item = (i32, i32)> {
    (0..radius)
        .flat_map(move |row| (0..radius).map(move |column| (column, row)))
        .filter(move |&(column, row)| {
            let distance = from_centre(radius, column).hypot(from_centre(radius, row));
            distance <= f32::from(radius) - 0.5
        })
        .map(|(column, row)| (i32::from(column), i32::from(row)))
}

pub fn inside_bottom_corners(area: Rectangle) -> Vec<(i32, i32)> {
    let radius = TitleBarTokens::for_scheme(ColourScheme::DEFAULT).corner_radius();
    let right = area.x + area.width - 1;
    let bottom = area.y + area.height - 1;
    inside_curve(u16::try_from(radius).unwrap_or_default())
        .flat_map(|(column, row)| {
            [
                (area.x + column, bottom - row),
                (right - column, bottom - row),
            ]
        })
        .collect()
}

pub fn outermost_corners(area: Rectangle) -> [(i32, i32); 4] {
    let right = area.x + area.width - 1;
    let bottom = area.y + area.height - 1;
    [
        (area.x, area.y),
        (right, area.y),
        (area.x, bottom),
        (right, bottom),
    ]
}

pub fn is_shadow_over_background([blue, green, red, _]: [u8; 4]) -> bool {
    blue == green && green == red && red < BACKGROUND_COLOUR[0]
}
