use openlde_compositor::{CapturedFrame, RunningCompositor};
use openlde_shell_interface::{ShellImage, TitleBarLayout, TitleBarPainter};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::Rectangle;

const LEFT_BUTTON: u32 = 0x110;
const DRAG: (f64, f64) = (20.0, 10.0);

pub type Samples = [Option<[u8; 4]>; 4];
type Corner = ((i32, i32), (i32, i32));

type Pixels = Vec<(i32, i32)>;

pub fn corners(area: Rectangle) -> [Corner; 4] {
    let right = area.x + area.width - 1;
    let bottom = area.y + area.height - 1;
    [
        ((area.x, area.y), (1, 1)),
        ((right, area.y), (-1, 1)),
        ((area.x, bottom), (1, -1)),
        ((right, bottom), (-1, -1)),
    ]
}

pub fn sample_corner(
    capture: &CapturedFrame,
    ((x, y), (right, down)): Corner,
    insets: [(i32, i32); 4],
) -> Samples {
    insets.map(|(horizontal, vertical)| {
        let column = u32::try_from(x + right * horizontal).ok()?;
        let row = u32::try_from(y + down * vertical).ok()?;
        capture.pixel_at(column, row)
    })
}

fn painted_title_bar(width: i32) -> ShellImage {
    let layout = TitleBarLayout::builder()
        .window_width(width.cast_unsigned())
        .tokens(TitleBarTokens::for_scheme(ColourScheme::DEFAULT))
        .build();
    TitleBarPainter::paint(&layout)
}

fn is_transparent(image: &ShellImage, (column, row): (i32, i32)) -> bool {
    let index = row.cast_unsigned() * image.width() + column.cast_unsigned();
    usize::try_from(index)
        .ok()
        .and_then(|index| image.rgba().as_chunks::<4>().0.get(index))
        .is_some_and(|channels| channels.ends_with(&[0]))
}

fn top_corner_pixels(width: i32, radius: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..radius).flat_map(move |row| {
        (0..radius)
            .chain(width - radius..width)
            .map(move |column| (column, row))
    })
}

fn drags_the_window(
    running: &RunningCompositor,
    title: &str,
    (column, row): (i32, i32),
) -> Option<bool> {
    let before = running.window_frame(title).ok()??;
    let (x, y) = (f64::from(before.x + column), f64::from(before.y + row));
    running.move_pointer_to(x, y).ok()?;
    running.press_pointer_button(LEFT_BUTTON).ok()?;
    running.move_pointer_to(x + DRAG.0, y + DRAG.1).ok()?;
    let during = running.window_frame(title).ok()??;
    running.move_pointer_to(x, y).ok()?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    Some(during != before)
}

pub fn transparency_and_passes(
    running: &RunningCompositor,
    title: &str,
    radius: i32,
) -> Option<(Pixels, Pixels)> {
    let width = running.window_frame(title).ok()??.width;
    let image = painted_title_bar(width);
    let transparent = top_corner_pixels(width, radius)
        .filter(|&pixel| is_transparent(&image, pixel))
        .collect();
    let passed_through = top_corner_pixels(width, radius)
        .filter(|&pixel| drags_the_window(running, title, pixel) != Some(true))
        .collect();
    Some((transparent, passed_through))
}
