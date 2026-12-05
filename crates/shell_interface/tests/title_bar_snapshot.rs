use std::path::Path;

use openlde_end_to_end_testing::{ComparisonOutcome, ImageBuffer, ImageComparison};
use openlde_shell_interface::{ShellImage, TitleBarLayout, TitleBarPainter, TitleBarPart};
use openlde_theme::{Colour, ColourScheme, TitleBarTokens};

const SNAPSHOT_WIDTH: u32 = 480;
const WIDTHS: [u32; 3] = [160, 480, 1920];
const DIRECTIONS: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn channels(colour: Colour) -> [u8; 4] {
    [colour.red(), colour.green(), colour.blue(), colour.alpha()]
}

fn pixel(image: &ShellImage, (horizontal, vertical): (u32, u32)) -> Option<[u8; 4]> {
    if horizontal >= image.width() || vertical >= image.height() {
        return None;
    }
    let (pixels, _) = image.rgba().as_chunks::<4>();
    let index = usize::try_from(vertical * image.width() + horizontal).ok()?;
    pixels.get(index).copied()
}

fn button_centre(layout: &TitleBarLayout, part: TitleBarPart) -> Option<(u32, u32)> {
    let (left, top, width, height) = layout.button_bounds(part)?;
    Some((
        u32::try_from(left).ok()? + width / 2,
        u32::try_from(top).ok()? + height / 2,
    ))
}

fn assert_matches_approved(scheme: ColourScheme, name: &str) {
    let approved = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("{name}.png"));
    let output_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("title_bar_snapshot");
    assert!(
        approved.is_file(),
        "the approved image is missing, create {}; with any PNG at that path this test writes the painted image to {}/{name}.actual.png",
        approved.display(),
        output_directory.display()
    );
    let tokens = TitleBarTokens::for_scheme(scheme);
    let layout = TitleBarLayout::builder()
        .window_width(SNAPSHOT_WIDTH)
        .tokens(tokens)
        .build();
    let painted = TitleBarPainter::paint(&layout);
    let comparison = ImageComparison::builder()
        .channel_tolerance(2)
        .maximum_differing_pixels(0)
        .output_directory(output_directory)
        .build();
    let outcome =
        ImageBuffer::from_rgba(painted.width(), painted.height(), painted.rgba().to_vec())
            .and_then(|actual| comparison.compare_with_file(&actual, &approved));
    assert!(
        matches!(outcome, Ok(ComparisonOutcome::Match)),
        "the painted {scheme:?} title bar must match {}: {outcome:?}",
        approved.display()
    );
}

fn assert_size_follows_layout(image: &ShellImage, width: u32, tokens: TitleBarTokens) {
    assert_eq!(
        (image.width(), image.height()),
        (width, tokens.height()),
        "the image of a {width} px wide {tokens:?} bar must have the layout's size"
    );
    let expected_bytes = u64::from(width) * u64::from(tokens.height()) * 4;
    assert_eq!(
        u64::try_from(image.rgba().len()).ok(),
        Some(expected_bytes),
        "the {width} px wide {tokens:?} image must hold four bytes per pixel"
    );
}

fn assert_bar_shape(image: &ShellImage, tokens: TitleBarTokens) {
    let (width, height) = (image.width(), image.height());
    let background = Some(channels(tokens.background()));
    assert_eq!(
        pixel(image, (width / 4, height / 2)),
        background,
        "the drag area of a {width} px wide {tokens:?} bar must have the background colour"
    );
    for corner in [(0, 0), (width - 1, 0)] {
        assert_eq!(
            pixel(image, corner).map(|[_, _, _, alpha]| alpha),
            Some(0),
            "the top corner {corner:?} of a {width} px wide {tokens:?} bar must be fully transparent"
        );
    }
    for corner in [(0, height - 1), (width - 1, height - 1)] {
        assert_eq!(
            pixel(image, corner),
            background,
            "the bottom corner {corner:?} of a {width} px wide {tokens:?} bar must be opaque background"
        );
    }
}

fn keeps_straight_colour(sample: [u8; 4], tokens: TitleBarTokens) -> bool {
    let [red, green, blue, alpha] = sample;
    if alpha == 0 || alpha == u8::MAX {
        return true;
    }
    let rounding_error = 510 / u32::from(alpha) + 1;
    [red, green, blue]
        .into_iter()
        .zip(channels(tokens.background()))
        .all(|(actual, expected)| u32::from(actual.abs_diff(expected)) <= rounding_error)
}

fn assert_alpha_is_straight(image: &ShellImage, tokens: TitleBarTokens) {
    let (pixels, _) = image.rgba().as_chunks::<4>();
    let premultiplied = pixels
        .iter()
        .find(|sample| !keeps_straight_colour(**sample, tokens));
    assert_eq!(
        premultiplied, None,
        "partly transparent pixels of a {tokens:?} bar must keep the background colour, because alpha is straight"
    );
}

fn is_mostly_glyph_colour(sample: [u8; 4], tokens: TitleBarTokens) -> bool {
    sample
        .into_iter()
        .zip(channels(tokens.button_glyph()))
        .zip(channels(tokens.background()))
        .all(|((actual, glyph), background)| {
            actual.abs_diff(glyph) <= glyph.abs_diff(background) / 3 + 2
        })
}

fn assert_glyph_centres(image: &ShellImage, layout: &TitleBarLayout, tokens: TitleBarTokens) {
    for part in [TitleBarPart::Close, TitleBarPart::Minimize] {
        let sample = button_centre(layout, part).and_then(|centre| pixel(image, centre));
        assert!(
            sample.is_some_and(|sample| is_mostly_glyph_colour(sample, tokens)),
            "the centre of the {part:?} glyph in a {} px wide {tokens:?} bar must be the glyph colour, found {sample:?}",
            image.width()
        );
    }
    assert_eq!(
        button_centre(layout, TitleBarPart::Maximize).and_then(|centre| pixel(image, centre)),
        Some(channels(tokens.background())),
        "the inside of the maximize outline in a {} px wide {tokens:?} bar must be the background",
        image.width()
    );
}

fn assert_maximize_outline(image: &ShellImage, layout: &TitleBarLayout, tokens: TitleBarTokens) {
    let centre = button_centre(layout, TitleBarPart::Maximize);
    let reach = i32::try_from(tokens.button_diameter() / 2).unwrap_or_default();
    for (horizontal_step, vertical_step) in DIRECTIONS {
        let crosses_line = (1..=reach)
            .filter_map(|distance| {
                let (horizontal, vertical) = centre?;
                let position = (
                    horizontal.checked_add_signed(horizontal_step * distance)?,
                    vertical.checked_add_signed(vertical_step * distance)?,
                );
                pixel(image, position)
            })
            .any(|sample| sample != channels(tokens.background()));
        assert!(
            crosses_line,
            "the maximize outline of a {tokens:?} bar must have a side towards ({horizontal_step}, {vertical_step})"
        );
    }
}

#[test]
fn title_bar_matches_approved_light_image() {
    assert_matches_approved(ColourScheme::Light, "title_bar_light");
}

#[test]
fn title_bar_matches_approved_dark_image() {
    assert_matches_approved(ColourScheme::Dark, "title_bar_dark");
}

#[test]
fn title_bar_pixels_follow_the_tokens() {
    for scheme in [ColourScheme::Light, ColourScheme::Dark] {
        let tokens = TitleBarTokens::for_scheme(scheme);
        for width in WIDTHS {
            let layout = TitleBarLayout::builder()
                .window_width(width)
                .tokens(tokens)
                .build();
            let image = TitleBarPainter::paint(&layout);
            assert_size_follows_layout(&image, width, tokens);
            assert_bar_shape(&image, tokens);
            assert_alpha_is_straight(&image, tokens);
            assert_glyph_centres(&image, &layout, tokens);
            assert_maximize_outline(&image, &layout, tokens);
        }
    }
}
