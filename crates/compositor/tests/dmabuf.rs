mod dmabuf_support;
mod registry_support;
#[expect(dead_code, reason = "this test binary never leaves fullscreen")]
mod scanout_support;
mod screens_support;
mod support;
mod temporary_compositor;
mod temporary_compositor_stop;

use std::collections::BTreeSet;
use std::thread::sleep;
use std::time::Duration;

use openlde_compositor::{RunningCompositor, SurfaceSnapshot};
use openlde_end_to_end_testing::TestClient;
use smithay::backend::allocator::{Fourcc, Modifier};
use smithay::backend::renderer::ImportDma;
use smithay::backend::renderer::pixman::PixmanRenderer;

use dmabuf_support::{BufferRequest, ClientResult, DmabufClient};
use scanout_support::{ScanoutClient, screen_identifier, start_one_screen};
use support::start_compositor;

const EDGE: i32 = 64;
const STRIDE: u32 = 256;
const PLANE_LENGTH: u64 = 16_384;
const TOO_SHORT_PLANE_LENGTH: u64 = 1_024;
const READABLE_TITLE: &str = "Readable";
const SCREEN_SIZE: (i32, i32) = (640, 480);
const ROUND_LIMIT: usize = 60;
const ROUND_PAUSE: Duration = Duration::from_millis(16);

fn advertises_dmabuf(running: &RunningCompositor) -> bool {
    TestClient::connect(running.socket_path())
        .and_then(|client| client.global_interfaces())
        .is_ok_and(|globals| globals.iter().any(|global| global == "zwp_linux_dmabuf_v1"))
}

fn offscreen_renderer_formats() -> ClientResult<BTreeSet<(u32, u64)>> {
    Ok(PixmanRenderer::new()?
        .dmabuf_formats()
        .iter()
        .map(|format| (format.code as u32, u64::from(format.modifier)))
        .collect())
}

fn linear(code: Fourcc) -> (u32, u64) {
    (code as u32, u64::from(Modifier::Linear))
}

fn request(code: Fourcc, file_length: u64) -> BufferRequest {
    let (format, modifier) = linear(code);
    BufferRequest::builder()
        .format(format)
        .modifier(modifier)
        .width(EDGE)
        .height(EDGE)
        .stride(STRIDE)
        .file_length(file_length)
        .build()
}

fn frame_callback_arrives(running: &RunningCompositor, client: &mut ScanoutClient) -> bool {
    (0..ROUND_LIMIT).any(|_| {
        let presented = running.present_output(screen_identifier()).is_ok();
        sleep(ROUND_PAUSE);
        presented && client.frame_callback_done()
    })
}

#[test]
fn dmabuf_global_advertises_renderer_formats() {
    let running = start_compositor("dmabuf-formats").expect("start headless compositor");
    assert!(
        advertises_dmabuf(&running),
        "the compositor must advertise the zwp_linux_dmabuf_v1 global"
    );
    let mut client = DmabufClient::connect(running.socket_path()).expect("bind version 4");

    let feedback = client.default_feedback().expect("read default feedback");

    assert!(feedback.is_done(), "default feedback must end with done");
    assert_eq!(
        feedback.main_device().len(),
        size_of::<u64>(),
        "default feedback must name the main device"
    );
    let advertised = feedback.tranche_formats();
    for code in [Fourcc::Argb8888, Fourcc::Xrgb8888] {
        assert!(
            advertised.contains(&linear(code)),
            "{code:?} with the linear modifier must be advertised"
        );
    }
    assert_eq!(
        advertised,
        offscreen_renderer_formats().expect("read renderer formats"),
        "the advertised formats must be the ones the offscreen renderer imports"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn invalid_dmabuf_parameters_are_rejected() {
    let running = start_compositor("dmabuf-invalid").expect("start headless compositor");
    assert!(
        advertises_dmabuf(&running),
        "the compositor must advertise the zwp_linux_dmabuf_v1 global"
    );
    let mut bystander = DmabufClient::connect(running.socket_path()).expect("connect bystander");
    let unsupported = request(Fourcc::Yuyv, PLANE_LENGTH);
    let formats = offscreen_renderer_formats().expect("read renderer formats");
    assert!(
        !formats.contains(&linear(Fourcc::Yuyv)),
        "the test needs a format the renderer cannot import"
    );
    let too_short = request(Fourcc::Argb8888, TOO_SHORT_PLANE_LENGTH);

    for (case, invalid) in [("format", unsupported), ("plane", too_short)] {
        let mut client = DmabufClient::connect(running.socket_path()).expect("connect client");
        let answer = client.create_buffer(invalid).expect("create buffer");
        assert!(
            answer.is_rejection(),
            "an invalid {case} must be refused, the compositor answered {answer:?}"
        );
    }

    let feedback = bystander.default_feedback().expect("read default feedback");
    assert!(
        feedback.is_done(),
        "the compositor must keep serving the other clients"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn dmabuf_window_is_shown_after_its_buffer_is_readable() {
    let running = start_one_screen("dmabuf-readable").expect("start one screen");
    let mut client = ScanoutClient::open(running.socket_path(), READABLE_TITLE)
        .expect("map a window with a dmabuf and no acquire point");
    client
        .request_frame_callback()
        .expect("commit the dmabuf with a frame callback");

    let arrived = frame_callback_arrives(&running, &mut client);

    let buffer_sizes: Vec<_> = running
        .surface_snapshots()
        .expect("read snapshots")
        .iter()
        .map(SurfaceSnapshot::buffer_size)
        .collect();
    assert_eq!(
        (
            client.has_buffer(),
            running
                .window_frame(READABLE_TITLE)
                .expect("read the window frame")
                .is_some(),
            buffer_sizes,
            arrived
        ),
        (true, true, vec![Some(SCREEN_SIZE)], true),
        "(the client got a linear dmabuf, the window is mapped, buffer sizes of the surfaces, a frame callback arrived after rendered frames): a dmabuf that is readable must be applied once its blocker clears"
    );
    running.stop().expect("stop compositor");
}
