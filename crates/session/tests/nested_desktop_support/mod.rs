use std::fmt::Debug;
use std::fs::metadata;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use bon::Builder;
use openlde_compositor::{Compositor, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, NestedSession, TestClient, TestClientError, TestWindow, WindowRequest,
};

const HOST_SOCKET: &str = "host";
pub const WINDOW_WIDTH: u32 = 200;
pub const WINDOW_HEIGHT: u32 = 100;
pub const WINDOW_RGB: [u8; 3] = [200, 40, 120];
const FRAMES_WITH_WINDOW: u32 = 12;
const FRAME_PAUSE: Duration = Duration::from_millis(50);
const ENLARGED_HOST: (u32, u32) = (900, 600);

#[derive(Builder)]
pub struct Desktop {
    pub window: TestWindow,
    pub client: TestClient,
    pub session: NestedSession,
    pub host: RunningCompositor,
    pub socket_path: PathBuf,
}

fn is_socket(path: &Path) -> bool {
    metadata(path).is_ok_and(|metadata| metadata.file_type().is_socket())
}

pub fn failed<Failure: Debug>(step: &'static str) -> impl FnOnce(Failure) -> String {
    move |failure| format!("{step}: {failure:?}")
}

pub fn open_desktop(runtime_directory: &Path) -> Result<Desktop, String> {
    let host = Compositor::builder()
        .runtime_directory(runtime_directory.to_path_buf())
        .socket_name(HOST_SOCKET)
        .build()
        .start_headless()
        .map_err(failed("the headless host must start"))?;
    let session = NestedSession::builder()
        .binary(env!("CARGO_BIN_EXE_openlde"))
        .host_socket(runtime_directory.join(HOST_SOCKET))
        .runtime_directory(runtime_directory)
        .build()
        .start()
        .map_err(failed("the nested session must start"))?;
    let socket_path = runtime_directory.join(session.socket_name());
    if !is_socket(&socket_path) {
        return Err(format!(
            "the nested session must create its socket, {} is not a socket",
            socket_path.display()
        ));
    }
    let mut client =
        TestClient::connect(&socket_path).map_err(failed("the client must connect"))?;
    let window = open_test_window(&mut client).map_err(failed("the window must open"))?;
    Ok(Desktop::builder()
        .window(window)
        .client(client)
        .session(session)
        .host(host)
        .socket_path(socket_path)
        .build())
}

fn open_test_window(client: &mut TestClient) -> Result<TestWindow, TestClientError> {
    let [red, green, blue] = WINDOW_RGB;
    client.open_window(
        &WindowRequest::builder()
            .title("Smoke")
            .application_identifier("openlde.smoke")
            .width(WINDOW_WIDTH)
            .height(WINDOW_HEIGHT)
            .colour(Colour::opaque(red, green, blue))
            .opaque_buffer(true)
            .build(),
    )
}

pub fn draw_frames_resizing_the_host_once(desktop: &mut Desktop) -> Result<(), String> {
    (0..FRAMES_WITH_WINDOW).try_for_each(|frame| {
        if frame == FRAMES_WITH_WINDOW / 2 {
            desktop
                .host
                .resize_host(ENLARGED_HOST.0, ENLARGED_HOST.1)
                .map_err(failed("the host must resize"))?;
        }
        desktop.window.request_frame_callback();
        let _ = desktop.client.dispatch_pending();
        desktop
            .host
            .render_frame()
            .map_err(failed("the host must render a frame"))?;
        sleep(FRAME_PAUSE);
        Ok(())
    })
}
