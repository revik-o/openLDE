use bon::Builder;
use openlde_end_to_end_testing::{Colour, DecorationPreference, WindowRequest};
use openlde_window_management::Rectangle;

use crate::background_support::start_on_background;
use crate::maximize_support::bar_height;

const TITLE: &str = "Early";

type Sample = ((i32, i32), Option<[u8; 4]>);

#[derive(Builder)]
pub struct StartedFullscreen {
    pub initial_size: Option<(i32, i32)>,
    pub frame: Option<Rectangle>,
    pub samples: Vec<Sample>,
    pub output: Rectangle,
}

pub fn started_fullscreen() -> Option<StartedFullscreen> {
    let (mut client, running, _runtime_directory) =
        start_on_background("openlde-early-fullscreen-test-", [0, 0, 0, 255])?;
    let request = WindowRequest::builder()
        .title(TITLE)
        .application_identifier("org.openlde.Early")
        .width(200)
        .height(120)
        .colour(Colour::opaque(32, 96, 160))
        .decoration(DecorationPreference::ServerSide)
        .fullscreen(true)
        .build();
    let window = client.open_window(&request).ok()?;
    let capture = running.render_frame().ok()?;
    let output = Rectangle::builder()
        .x(0)
        .y(0)
        .width(capture.width().cast_signed())
        .height(capture.height().cast_signed())
        .build();
    let (right, bottom) = (output.width - 1, output.height - 1);
    let samples = [
        (0, 0),
        (right, 0),
        (output.width / 2, bar_height() / 2),
        (0, bottom),
        (right, bottom),
    ]
    .map(|(column, row)| {
        let colour = capture.pixel_at(column.cast_unsigned(), row.cast_unsigned());
        ((column, row), colour)
    });
    let started = StartedFullscreen::builder()
        .maybe_initial_size(window.initial_fullscreen_size())
        .maybe_frame(running.window_frame(TITLE).ok()?)
        .samples(samples.to_vec())
        .output(output)
        .build();
    Some(started)
}
