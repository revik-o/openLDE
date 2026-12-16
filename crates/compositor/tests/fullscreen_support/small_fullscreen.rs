use bon::Builder;
use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{
    Colour, DecorationPreference, TestClient, TestWindow, WindowRequest,
};
use openlde_window_management::Rectangle;
use tempfile::TempDir;

use crate::background_support::start_on_background;
use crate::maximize_support::FLOATING_CONTENT;

const BACKGROUND: [u8; 4] = [220, 220, 220, 255];
const BENEATH_COLOUR: [u8; 4] = [200, 40, 40, 255];
const BENEATH_TITLE: &str = "Beneath";
const BUFFER_TITLE: &str = "Small";
const BENEATH_SIZE: (u32, u32) = (700, 400);
const EDGE_INSET: i32 = 10;
pub const BUFFER_COLOUR: [u8; 4] = [32, 96, 160, 255];
pub const MARGIN: i32 = 5;

#[derive(Builder)]
pub struct SmallFullscreen {
    pub client: TestClient,
    pub running: RunningCompositor,
    pub beneath_window: TestWindow,
    pub window: TestWindow,
    pub beneath: Rectangle,
    #[expect(
        dead_code,
        reason = "keeps the runtime directory alive as long as the compositor"
    )]
    pub directory: TempDir,
}

fn request(title: &str, colour: [u8; 4], (width, height): (u32, u32)) -> WindowRequest {
    WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.FullscreenFill")
        .width(width)
        .height(height)
        .colour(Colour::opaque(colour[0], colour[1], colour[2]))
        .decoration(DecorationPreference::ServerSide)
        .build()
}

fn small_buffer_size() -> (u32, u32) {
    (
        FLOATING_CONTENT.0.cast_unsigned(),
        FLOATING_CONTENT.1.cast_unsigned(),
    )
}

pub fn centred_buffer(output: Rectangle) -> Rectangle {
    let (width, height) = FLOATING_CONTENT;
    Rectangle::builder()
        .x(output.x + (output.width - width) / 2)
        .y(output.y + (output.height - height) / 2)
        .width(width)
        .height(height)
        .build()
}

fn clear_of(buffer: Rectangle, (x, y): (i32, i32)) -> bool {
    x < buffer.x - MARGIN
        || x > buffer.x + buffer.width + MARGIN
        || y < buffer.y - MARGIN
        || y > buffer.y + buffer.height + MARGIN
}

pub fn beneath_points(beneath: Rectangle, buffer: Rectangle) -> Vec<(i32, i32)> {
    let middle = beneath.y + beneath.height / 2;
    [
        (beneath.x + EDGE_INSET, middle),
        (beneath.x + beneath.width - EDGE_INSET, middle),
        (
            beneath.x + beneath.width / 2,
            beneath.y + beneath.height - EDGE_INSET,
        ),
    ]
    .into_iter()
    .filter(|&point| clear_of(buffer, point))
    .collect()
}

pub fn open_small_fullscreen() -> Option<SmallFullscreen> {
    let (mut client, running, directory) =
        start_on_background("openlde-fullscreen-fill-", BACKGROUND)?;
    let beneath_request = request(BENEATH_TITLE, BENEATH_COLOUR, BENEATH_SIZE);
    let beneath_window = client.open_window(&beneath_request).ok()?;
    let beneath = running.window_frame(BENEATH_TITLE).ok()??;
    let small_request = request(BUFFER_TITLE, BUFFER_COLOUR, small_buffer_size());
    let window = client.open_window(&small_request).ok()?;
    client.request_fullscreen(&window).ok()?;
    client
        .commit_window_size(&window, small_buffer_size())
        .ok()?;
    let desktop = SmallFullscreen::builder()
        .client(client)
        .running(running)
        .beneath_window(beneath_window)
        .window(window)
        .beneath(beneath)
        .directory(directory)
        .build();
    Some(desktop)
}
