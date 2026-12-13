use std::env::var_os;
use std::ffi::OsString;
use std::fs::{create_dir_all, write};
use std::io::{Error as InputOutputError, Write, stdout};
use std::path::{Path, PathBuf};
use std::process::Output;

use openlde_compositor::{Compositor, CompositorError, HeadlessOutput, RunningCompositor};
use openlde_end_to_end_testing::{TestBinaryRun, process_runtime_directory};

pub const OUTPUT_WIDTH: u32 = 640;
pub const OUTPUT_HEIGHT: u32 = 480;
pub const BACKGROUND_COLOUR: [u8; 4] = [18, 22, 28, 255];
pub const ARROW_COLOUR: [u8; 4] = [255, 0, 0, 255];

const THEMED_PROCESS: &str = "OPENLDE_CURSOR_THEMED_PROCESS";
const THEME_NAME: &str = "fixture";
const THEME_REPORT_PROCESS: &str = "OPENLDE_CURSOR_THEME_REPORT_PROCESS";
const THEME_ANNOUNCEMENT: &str = "theme-directory=";
const CURSOR_EDGE: u32 = 8;
const ARROW_PIXEL: u32 = 0xffff_0000;
const BEAM_PIXEL: u32 = 0xff00_00ff;
const ARROW_FILES: [&str; 2] = ["default", "left_ptr"];
const BEAM_FILES: [&str; 2] = ["text", "xterm"];
const FILE_MAGIC: [u8; 4] = *b"Xcur";
const FILE_HEADER_LENGTH: u32 = 16;
const FILE_VERSION: u32 = 0x0001_0000;
const TABLE_ENTRY_LENGTH: u32 = 12;
const IMAGE_TYPE: u32 = 0xfffd_0002;
const IMAGE_HEADER_LENGTH: u32 = 36;
const IMAGE_VERSION: u32 = 1;

fn encode_cursor(pixel: u32) -> Vec<u8> {
    let image_offset = FILE_HEADER_LENGTH + TABLE_ENTRY_LENGTH;
    let file_words = [
        FILE_HEADER_LENGTH,
        FILE_VERSION,
        1,
        IMAGE_TYPE,
        CURSOR_EDGE,
        image_offset,
    ];
    let image_words = [
        IMAGE_HEADER_LENGTH,
        IMAGE_TYPE,
        CURSOR_EDGE,
        IMAGE_VERSION,
        CURSOR_EDGE,
        CURSOR_EDGE,
        0,
        0,
        0,
    ];
    let pixels = (0..CURSOR_EDGE * CURSOR_EDGE).map(|_| pixel);
    FILE_MAGIC
        .into_iter()
        .chain(
            file_words
                .into_iter()
                .chain(image_words)
                .chain(pixels)
                .flat_map(u32::to_le_bytes),
        )
        .collect()
}

fn write_fixture_theme(root: &Path) -> Result<(), InputOutputError> {
    let cursors = root.join(THEME_NAME).join("cursors");
    create_dir_all(&cursors)?;
    write(
        root.join(THEME_NAME).join("index.theme"),
        format!("[Icon Theme]\nName={THEME_NAME}\n"),
    )?;
    ARROW_FILES
        .into_iter()
        .map(|name| (name, ARROW_PIXEL))
        .chain(BEAM_FILES.into_iter().map(|name| (name, BEAM_PIXEL)))
        .try_for_each(|(name, pixel)| write(cursors.join(name), encode_cursor(pixel)))
}

fn write_theme_of_this_process(test_name: &str) -> Result<PathBuf, InputOutputError> {
    let themes = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cursor-themes");
    let root = process_runtime_directory(&themes, test_name)?;
    write_fixture_theme(&root)?;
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
        .and_then(|root| writeln!(stdout(), "{THEME_ANNOUNCEMENT}{}", root.display()));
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

fn run_in_themed_process(test_name: &str) -> Result<Output, InputOutputError> {
    let root = write_theme_of_this_process(test_name)?;
    let environment = [
        ("XCURSOR_PATH", root.into_os_string()),
        ("XCURSOR_THEME", OsString::from(THEME_NAME)),
        ("XCURSOR_SIZE", OsString::from(CURSOR_EDGE.to_string())),
    ]
    .map(|(name, value)| (name.to_owned(), value))
    .to_vec();
    same_test_again(test_name, THEMED_PROCESS, environment).run()
}

fn failure_in_themed_process(test_name: &str) -> Option<String> {
    match run_in_themed_process(test_name) {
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
    if var_os(THEMED_PROCESS).is_some() {
        return true;
    }
    let failure = failure_in_themed_process(test_name);
    assert!(
        failure.is_none(),
        "{test_name} failed in a process with the fixture cursor theme:\n{}",
        failure.unwrap_or_default()
    );
    false
}

pub fn start_cursor_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory: PathBuf =
        process_runtime_directory(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
            .map_err(|_| CompositorError::Unavailable)?;
    let output = HeadlessOutput::builder()
        .width(OUTPUT_WIDTH)
        .height(OUTPUT_HEIGHT)
        .scale(1.0)
        .build();
    Compositor::builder()
        .headless_output(output)
        .background_colour(BACKGROUND_COLOUR)
        .runtime_directory(runtime_directory)
        .socket_name("wl-cursor")
        .build()
        .start_headless()
}
