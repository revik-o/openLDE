use std::env::var_os;
use std::ffi::OsString;
use std::fs::{create_dir_all, write};
use std::io::{Error as InputOutputError, Write, stdout};
use std::path::{Path, PathBuf};
use std::process::Output;

use bon::Builder;
use openlde_compositor::{Compositor, CompositorError, HeadlessOutput};
use openlde_end_to_end_testing::{TestBinaryRun, runtime_directory};
use tempfile::TempDir;

use crate::temporary_compositor::{TemporaryCompositor, temporary_directory};

pub const OUTPUT_WIDTH: u32 = 640;
pub const OUTPUT_HEIGHT: u32 = 480;
pub const BACKGROUND_COLOUR: [u8; 4] = [18, 22, 28, 255];
pub const ARROW_COLOUR: [u8; 4] = [255, 0, 0, 255];
pub const BEAM_COLOUR: [u8; 4] = [0, 0, 255, 255];
pub const HORIZONTAL_RESIZE_COLOUR: [u8; 4] = [0, 255, 0, 255];
pub const DIAGONAL_RESIZE_COLOUR: [u8; 4] = [255, 255, 0, 255];
pub const SHAKE_LARGE_COLOUR: [u8; 4] = [255, 0, 255, 255];
pub const CURSOR_EDGE: u32 = 8;

const THEMED_PROCESS: &str = "OPENLDE_CURSOR_THEMED_PROCESS";
const THEME_NAME: &str = "fixture";
const THEME_REPORT_PROCESS: &str = "OPENLDE_CURSOR_THEME_REPORT_PROCESS";
const THEME_ANNOUNCEMENT: &str = "theme-directory=";
const SHAKE_THEME_NAME: &str = "shake_fixture";
const SHAKE_MEDIUM_COLOUR: [u8; 4] = [255, 128, 0, 255];
const SHAKE_MEDIUM_EDGE: u32 = 24;
const SHAKE_LARGE_EDGE: u32 = 48;
const PIXEL_BYTES: u32 = 4;
const ARROW_PIXEL: u32 = cursor_pixel(ARROW_COLOUR);
const SHAKE_MEDIUM_PIXEL: u32 = cursor_pixel(SHAKE_MEDIUM_COLOUR);
const SHAKE_LARGE_PIXEL: u32 = cursor_pixel(SHAKE_LARGE_COLOUR);
const BEAM_PIXEL: u32 = cursor_pixel(BEAM_COLOUR);
const HORIZONTAL_RESIZE_PIXEL: u32 = cursor_pixel(HORIZONTAL_RESIZE_COLOUR);
const DIAGONAL_RESIZE_PIXEL: u32 = cursor_pixel(DIAGONAL_RESIZE_COLOUR);
const ARROW_FILES: [&str; 2] = ["default", "left_ptr"];
const BEAM_FILES: [&str; 2] = ["text", "xterm"];
const RESIZE_FILES: [(&str, u32); 2] = [
    ("ew-resize", HORIZONTAL_RESIZE_PIXEL),
    ("nwse-resize", DIAGONAL_RESIZE_PIXEL),
];
const FILE_MAGIC: [u8; 4] = *b"Xcur";
const FILE_HEADER_LENGTH: u32 = 16;
const FILE_VERSION: u32 = 0x0001_0000;
const TABLE_ENTRY_LENGTH: u32 = 12;
const IMAGE_TYPE: u32 = 0xfffd_0002;
const IMAGE_HEADER_LENGTH: u32 = 36;
const IMAGE_VERSION: u32 = 1;

const fn cursor_pixel([red, green, blue, alpha]: [u8; 4]) -> u32 {
    u32::from_be_bytes([alpha, red, green, blue])
}

#[derive(Builder)]
struct CursorImage {
    edge: u32,
    pixel: u32,
    hot_spot: u32,
}

fn image_words(image: &CursorImage) -> impl Iterator<Item = u32> {
    [
        IMAGE_HEADER_LENGTH,
        IMAGE_TYPE,
        image.edge,
        IMAGE_VERSION,
        image.edge,
        image.edge,
        image.hot_spot,
        image.hot_spot,
        0,
    ]
    .into_iter()
    .chain((0..image.edge * image.edge).map(|_| image.pixel))
}

fn encode_cursor(images: &[CursorImage]) -> Vec<u8> {
    let count = u32::try_from(images.len()).unwrap_or_default();
    let table_end = FILE_HEADER_LENGTH + TABLE_ENTRY_LENGTH * count;
    let table = images
        .iter()
        .scan(table_end, |offset, image| {
            let entry = [IMAGE_TYPE, image.edge, *offset];
            *offset += IMAGE_HEADER_LENGTH + image.edge * image.edge * PIXEL_BYTES;
            Some(entry)
        })
        .flatten();
    FILE_MAGIC
        .into_iter()
        .chain(
            [FILE_HEADER_LENGTH, FILE_VERSION, count]
                .into_iter()
                .chain(table)
                .chain(images.iter().flat_map(image_words))
                .flat_map(u32::to_le_bytes),
        )
        .collect()
}

fn single_image(pixel: u32) -> Vec<CursorImage> {
    vec![
        CursorImage::builder()
            .edge(CURSOR_EDGE)
            .pixel(pixel)
            .hot_spot(0)
            .build(),
    ]
}

fn growing_arrow() -> Vec<CursorImage> {
    [
        (CURSOR_EDGE, ARROW_PIXEL),
        (SHAKE_MEDIUM_EDGE, SHAKE_MEDIUM_PIXEL),
        (SHAKE_LARGE_EDGE, SHAKE_LARGE_PIXEL),
    ]
    .into_iter()
    .map(|(edge, pixel)| {
        CursorImage::builder()
            .edge(edge)
            .pixel(pixel)
            .hot_spot(edge / 4)
            .build()
    })
    .collect()
}

fn write_theme(root: &Path, name: &str, arrow: &[CursorImage]) -> Result<(), InputOutputError> {
    let cursors = root.join(name).join("cursors");
    create_dir_all(&cursors)?;
    write(
        root.join(name).join("index.theme"),
        format!("[Icon Theme]\nName={name}\n"),
    )?;
    ARROW_FILES
        .into_iter()
        .map(|file| (file, encode_cursor(arrow)))
        .chain(
            BEAM_FILES
                .into_iter()
                .map(|file| (file, encode_cursor(&single_image(BEAM_PIXEL)))),
        )
        .chain(
            RESIZE_FILES
                .into_iter()
                .map(|(file, pixel)| (file, encode_cursor(&single_image(pixel)))),
        )
        .try_for_each(|(file, bytes)| write(cursors.join(file), bytes))
}

fn write_fixture_theme(root: &Path) -> Result<(), InputOutputError> {
    write_theme(root, THEME_NAME, &single_image(ARROW_PIXEL))?;
    write_theme(root, SHAKE_THEME_NAME, &growing_arrow())
}

fn write_theme_of_this_process(test_name: &str) -> Result<TempDir, InputOutputError> {
    let root = runtime_directory(&format!("openlde-cursor-theme-{test_name}-"))?;
    write_fixture_theme(root.path())?;
    Ok(root)
}

fn same_test_again(
    test_name: &str,
    marker: &str,
    environment: Vec<(String, OsString)>,
) -> TestBinaryRun {
    TestBinaryRun::builder()
        .test_name(test_name)
        .marker_variable(marker)
        .include_ignored(true)
        .single_threaded(true)
        .environment(environment)
        .build()
}

pub fn has_announced_theme_directory(test_name: &str) -> bool {
    if var_os(THEME_REPORT_PROCESS).is_none() {
        return false;
    }
    let announced = write_theme_of_this_process(test_name)
        .and_then(|root| writeln!(stdout(), "{THEME_ANNOUNCEMENT}{}", root.path().display()));
    assert!(
        announced.is_ok(),
        "could not announce the theme directory: {announced:?}"
    );
    true
}

pub fn theme_directory_of_another_process(
    test_name: &str,
) -> Result<Option<PathBuf>, InputOutputError> {
    same_test_again(test_name, THEME_REPORT_PROCESS, Vec::new()).announced_path(THEME_ANNOUNCEMENT)
}

fn run_in_themed_process(test_name: &str, theme: &str) -> Result<Output, InputOutputError> {
    let root = write_theme_of_this_process(test_name)?;
    let environment = [
        ("XCURSOR_PATH", OsString::from(root.path())),
        ("XCURSOR_THEME", OsString::from(theme)),
        ("XCURSOR_SIZE", OsString::from(CURSOR_EDGE.to_string())),
    ]
    .map(|(name, value)| (name.to_owned(), value))
    .to_vec();
    same_test_again(test_name, THEMED_PROCESS, environment).run()
}

fn failure_in_themed_process(test_name: &str, theme: &str) -> Option<String> {
    match run_in_themed_process(test_name, theme) {
        Ok(output) if output.status.success() => None,
        Ok(output) => Some(format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )),
        Err(error) => Some(format!("could not start the test process: {error}")),
    }
}

pub fn is_inside_fixture_theme(test_name: &str) -> bool {
    is_inside_theme(test_name, THEME_NAME)
}

pub fn is_inside_shake_theme(test_name: &str) -> bool {
    is_inside_theme(test_name, SHAKE_THEME_NAME)
}

fn is_inside_theme(test_name: &str, theme: &str) -> bool {
    if var_os(THEMED_PROCESS).is_some() {
        return true;
    }
    let failure = failure_in_themed_process(test_name, theme);
    assert!(
        failure.is_none(),
        "{test_name} failed in a process with the fixture cursor theme:\n{}",
        failure.unwrap_or_default()
    );
    false
}

pub fn start_cursor_compositor(name: &str) -> Result<TemporaryCompositor, CompositorError> {
    let output = HeadlessOutput::builder()
        .width(OUTPUT_WIDTH)
        .height(OUTPUT_HEIGHT)
        .scale(1.0)
        .build();
    let directory = temporary_directory(name)?;
    let compositor = Compositor::builder()
        .headless_output(output)
        .background_colour(BACKGROUND_COLOUR)
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wl-cursor")
        .build();
    TemporaryCompositor::start(compositor, directory)
}
