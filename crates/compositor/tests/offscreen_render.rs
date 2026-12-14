use openlde_compositor::{Compositor, HeadlessOutput};

mod temporary_compositor;
mod temporary_compositor_stop;

use temporary_compositor::{TemporaryCompositor, temporary_directory};

#[test]
fn empty_output_renders_the_background_colour() {
    let background_colour = [18, 22, 28, 255];
    let output = HeadlessOutput::builder()
        .width(640)
        .height(480)
        .scale(1.0)
        .build();
    let directory = temporary_directory("offscreen").expect("create runtime directory");
    let compositor = Compositor::builder()
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wl-off")
        .headless_output(output)
        .background_colour(background_colour)
        .build();
    let running = TemporaryCompositor::start(compositor, directory).expect("start compositor");
    let rendered = running.render_frame();
    running.stop().expect("stop compositor");
    let frame = rendered.expect("render offscreen frame");
    assert_eq!(frame.width(), 640, "frame width must match output");
    assert_eq!(frame.height(), 480, "frame height must match output");
    let wrong_pixel = (0..480)
        .flat_map(|y| (0..640).map(move |x| (x, y)))
        .find_map(|(x, y)| {
            let pixel = frame.pixel_at(x, y);
            (pixel != Some(background_colour)).then_some((x, y, pixel))
        });
    assert_eq!(wrong_pixel, None, "every pixel must match background");
    assert_eq!(frame.pixel_at(640, 0), None, "width is out of bounds");
    assert_eq!(frame.pixel_at(0, 480), None, "height is out of bounds");
}
