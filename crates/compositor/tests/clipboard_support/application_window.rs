use openlde_compositor::RunningCompositor;
use openlde_end_to_end_testing::{Colour, TestClient, TestClientError, TestWindow, WindowRequest};

pub fn open_application(
    running: &RunningCompositor,
    title: &str,
) -> Result<(TestClient, TestWindow), TestClientError> {
    let mut client = TestClient::connect(running.socket_path())?;
    let request = WindowRequest::builder()
        .title(title)
        .application_identifier("org.openlde.Clipboard")
        .width(200)
        .height(100)
        .colour(Colour::opaque(90, 120, 200))
        .build();
    let window = client.open_window(&request)?;
    Ok((client, window))
}
