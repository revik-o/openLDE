use openlde_end_to_end_testing::{
    Colour, Rectangle as GeometryRectangle, TestClient, TestClientError, TestWindow, WindowRequest,
};

pub const WINDOW_WIDTH: u32 = 200;
pub const WINDOW_HEIGHT: u32 = 100;
const SHADOW_MARGIN: u32 = 10;

pub fn open_coloured_window(
    client: &mut TestClient,
    [red, green, blue, _]: [u8; 4],
) -> Result<TestWindow, TestClientError> {
    let inset_geometry = GeometryRectangle::builder()
        .x(SHADOW_MARGIN)
        .y(SHADOW_MARGIN)
        .width(WINDOW_WIDTH - 2 * SHADOW_MARGIN)
        .height(WINDOW_HEIGHT - 2 * SHADOW_MARGIN)
        .build();
    let request = WindowRequest::builder()
        .title("Rendered")
        .application_identifier("org.openlde.Rendered")
        .width(WINDOW_WIDTH)
        .height(WINDOW_HEIGHT)
        .colour(Colour::opaque(red, green, blue))
        .window_geometry(inset_geometry)
        .build();
    client.open_window(&request)
}
