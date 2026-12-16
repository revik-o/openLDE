use openlde_compositor::CapturedFrame;
use openlde_window_management::Rectangle;

use super::small_fullscreen::{
    BUFFER_COLOUR, MARGIN, beneath_points, centred_buffer, open_small_fullscreen,
};

pub const BLACK: [u8; 4] = [0, 0, 0, 255];

type Sample = ((i32, i32), Option<[u8; 4]>);
type Filled = (bool, bool, Vec<Sample>);

pub fn shown(capture: &CapturedFrame, (x, y): (i32, i32)) -> Sample {
    let colour = u32::try_from(x)
        .ok()
        .zip(u32::try_from(y).ok())
        .and_then(|(column, row)| capture.pixel_at(column, row));
    ((x, y), colour)
}

pub fn output_of(capture: &CapturedFrame) -> Rectangle {
    Rectangle::builder()
        .x(0)
        .y(0)
        .width(capture.width().cast_signed())
        .height(capture.height().cast_signed())
        .build()
}

fn beside_points(output: Rectangle, buffer: Rectangle) -> Vec<(i32, i32)> {
    let (middle_x, middle_y) = (buffer.x + buffer.width / 2, buffer.y + buffer.height / 2);
    vec![
        (output.x, output.y),
        (output.x + output.width - 1, output.y),
        (output.x, output.y + output.height - 1),
        (output.x + output.width - 1, output.y + output.height - 1),
        (buffer.x - MARGIN, middle_y),
        (buffer.x + buffer.width + MARGIN, middle_y),
        (middle_x, buffer.y - MARGIN),
        (middle_x, buffer.y + buffer.height + MARGIN),
    ]
}

fn inside_points(buffer: Rectangle) -> Vec<(i32, i32)> {
    vec![
        (buffer.x + 1, buffer.y + 1),
        (buffer.x + buffer.width / 2, buffer.y + buffer.height / 2),
        (buffer.x + buffer.width - 2, buffer.y + buffer.height - 2),
    ]
}

pub fn centred_on_black() -> Option<Filled> {
    let desktop = open_small_fullscreen()?;
    let capture = desktop.running.render_frame().ok()?;
    let output = output_of(&capture);
    let buffer = centred_buffer(output);
    let over_beneath = beneath_points(desktop.beneath, buffer);
    let enough_beneath = over_beneath.len() >= 2;
    let centred = inside_points(buffer)
        .into_iter()
        .map(|point| shown(&capture, point))
        .all(|(_, colour)| colour == Some(BUFFER_COLOUR));
    let not_black: Vec<_> = beside_points(output, buffer)
        .into_iter()
        .chain(over_beneath)
        .map(|point| shown(&capture, point))
        .filter(|&(_, colour)| colour != Some(BLACK))
        .collect();
    Some((centred, enough_beneath, not_black))
}
