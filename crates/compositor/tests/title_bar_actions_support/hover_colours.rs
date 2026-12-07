use openlde_compositor::RunningCompositor;
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

use super::{close_button_bounds, poll_until};

const SCHEMES: [ColourScheme; 2] = [ColourScheme::Light, ColourScheme::Dark];

pub fn bounded_pixels((left, top, width, height): (i32, i32, u32, u32)) -> Vec<(u32, u32)> {
    (0..height.cast_signed())
        .flat_map(|row| (0..width.cast_signed()).map(move |column| (left + column, top + row)))
        .filter_map(|(x, y)| u32::try_from(x).ok().zip(u32::try_from(y).ok()))
        .collect()
}

pub fn colours_at(running: &RunningCompositor, pixels: &[(u32, u32)]) -> Option<Vec<[u8; 4]>> {
    let frame = running.render_frame().ok()?;
    pixels.iter().map(|&(x, y)| frame.pixel_at(x, y)).collect()
}

pub fn close_hover_count(colours: &[[u8; 4]]) -> usize {
    let hover_colours = SCHEMES
        .into_iter()
        .map(|scheme| TitleBarTokens::for_scheme(scheme).close_hover_background())
        .map(|colour| [colour.red(), colour.green(), colour.blue(), colour.alpha()])
        .collect::<Vec<_>>();
    colours
        .iter()
        .filter(|colour| hover_colours.contains(colour))
        .count()
}

pub fn lower_right_inside((left, top, width, height): (i32, i32, u32, u32)) -> (i32, i32) {
    (
        left + width.cast_signed() - 2,
        top + height.cast_signed() - 2,
    )
}

pub fn is_lit(hover_count: usize, pixel_count: usize) -> bool {
    hover_count > pixel_count / 4
}

pub fn settled_close_hover(
    running: &RunningCompositor,
    frame: Rectangle,
    lit: bool,
) -> Option<(usize, usize)> {
    let pixels = bounded_pixels(close_button_bounds(frame)?);
    let total = pixels.len();
    poll_until(
        || colours_at(running, &pixels).map(|colours| close_hover_count(&colours)),
        |&count| is_lit(count, total) == lit && (lit || count == 0),
    )
    .map(|count| (count, total))
}
