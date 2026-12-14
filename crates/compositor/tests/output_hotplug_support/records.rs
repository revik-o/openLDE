use openlde_compositor::HeadlessOutput;
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

pub type Placement = (Option<(i32, i32)>, Option<Rectangle>);

pub fn output(identifier: u64, (width, height): (u32, u32)) -> OutputRecord {
    OutputRecord::builder()
        .identifier(OutputIdentifier::new(identifier))
        .name(format!("TEST-{identifier}"))
        .pixel_width(width)
        .pixel_height(height)
        .scale(1.0)
        .build()
}

pub fn single_screen() -> HeadlessOutput {
    HeadlessOutput::builder()
        .width(1280)
        .height(800)
        .scale(1.0)
        .build()
}

pub fn filling(x: i32, (width, height): (i32, i32)) -> Placement {
    let frame = Rectangle::builder()
        .x(x)
        .y(0)
        .width(width)
        .height(height)
        .build();
    (Some((width, height)), Some(frame))
}
