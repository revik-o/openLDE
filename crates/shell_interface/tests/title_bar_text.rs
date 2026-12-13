mod approved_image;
#[path = "../src/shell_fonts.rs"]
mod shell_fonts;

use std::collections::BTreeSet;

use openlde_shell_interface::{TitleBarLayout, TitleBarPainter};
use openlde_theme::{ColourScheme, TitleBarTokens};

use crate::approved_image::assert_matches_approved;
use crate::shell_fonts::{FONT_FAMILY, bundled_font_system};

const SCHEMES: [ColourScheme; 2] = [ColourScheme::Light, ColourScheme::Dark];
const WIDTHS: [u32; 3] = [160, 480, 1920];
const SNAPSHOT_WIDTH: u32 = 480;
const LONG_TITLE_LENGTH: usize = 300;
const ELLIPSIS_DOT_MAXIMUM_ROWS: usize = 4;
const NARROW_WIDTH: u32 = 160;
const ZERO_WIDTH_PREFIX_LENGTH: usize = 80;
const VERY_WIDE_WIDTH: u32 = 70_000;

fn layout(window_width: u32, scheme: ColourScheme) -> TitleBarLayout {
    TitleBarLayout::builder()
        .window_width(window_width)
        .tokens(TitleBarTokens::for_scheme(scheme))
        .build()
}

fn title_columns(layout: &TitleBarLayout) -> (u32, u32) {
    let (left, _, width, _) = layout.title_bounds();
    (left.unsigned_abs(), left.unsigned_abs() + width)
}

fn title_ink(layout: &TitleBarLayout, title: &str) -> Vec<(u32, u32)> {
    let titled = TitleBarPainter::paint_with_title(layout, title);
    let untitled = TitleBarPainter::paint(layout);
    assert_eq!(
        (titled.width(), titled.height(), titled.rgba().len()),
        (untitled.width(), untitled.height(), untitled.rgba().len()),
        "a titled bar must have the size of the untitled bar"
    );
    let (titled_pixels, _) = titled.rgba().as_chunks::<4>();
    let (untitled_pixels, _) = untitled.rgba().as_chunks::<4>();
    (0_u32..)
        .zip(titled_pixels.iter().zip(untitled_pixels))
        .filter(|(_, (with_title, without_title))| with_title != without_title)
        .map(|(index, _)| (index % titled.width(), index / titled.width()))
        .collect()
}

fn inked_columns(ink: &[(u32, u32)]) -> Option<(u32, u32)> {
    let columns = ink.iter().map(|(column, _)| *column);
    columns.clone().min().zip(columns.max())
}

fn assert_centred_inside_title_bounds(layout: &TitleBarLayout, scheme: ColourScheme) {
    let (start, end) = title_columns(layout);
    let columns = inked_columns(&title_ink(layout, "Files"));
    assert!(
        columns.is_some_and(|(first, last)| first >= start && last < end),
        "the {scheme:?} title must ink pixels, all inside the title columns {start}..{end}, found the inked columns {columns:?}"
    );
    assert!(
        columns.is_some_and(|(first, last)| (first + last + 1).abs_diff(start + end) <= 2),
        "the {scheme:?} title must be centred within 1 px in the title columns {start}..{end}, found the inked columns {columns:?}"
    );
}

fn assert_elided_inside_title_bounds(layout: &TitleBarLayout, scheme: ColourScheme) {
    let (start, end) = title_columns(layout);
    let ink = title_ink(layout, &"H".repeat(LONG_TITLE_LENGTH));
    let columns = inked_columns(&ink);
    assert!(
        columns.is_some_and(|(_, last)| last < end),
        "the long {scheme:?} title must ink pixels and none right of the title columns {start}..{end}, found the inked columns {columns:?}"
    );
    assert!(
        columns.is_some_and(|(first, last)| last - first + 1 < end - start),
        "the long {scheme:?} title must be narrower than the title columns {start}..{end}, found the inked columns {columns:?}"
    );
    let last_column_rows = ink
        .iter()
        .filter(|(column, _)| columns.is_some_and(|(_, last)| *column == last))
        .count();
    assert!(
        last_column_rows <= ELLIPSIS_DOT_MAXIMUM_ROWS,
        "the long {scheme:?} title must end in the dot of an ellipsis, not in a letter, found {last_column_rows} inked rows in its last column"
    );
}

#[test]
fn title_is_drawn_inside_the_title_bounds() {
    for scheme in SCHEMES {
        for width in WIDTHS {
            assert_centred_inside_title_bounds(&layout(width, scheme), scheme);
        }
    }
}

#[test]
fn long_title_is_elided_before_the_buttons() {
    for scheme in SCHEMES {
        for width in WIDTHS {
            assert_elided_inside_title_bounds(&layout(width, scheme), scheme);
        }
    }
}

#[test]
fn titled_bar_matches_approved_light_image() {
    let active = TitleBarLayout::builder()
        .window_width(SNAPSHOT_WIDTH)
        .tokens(TitleBarTokens::for_scheme(ColourScheme::Light))
        .active(true)
        .build();
    let painted = TitleBarPainter::paint_with_title(&active, "Files");
    assert_matches_approved(&painted, "title_bar_titled_light");
}

#[test]
fn fitting_title_behind_zero_width_characters_is_not_elided() {
    let padded = format!("{}Files", "\u{200B}".repeat(ZERO_WIDTH_PREFIX_LENGTH));
    for scheme in SCHEMES {
        let layout = layout(NARROW_WIDTH, scheme);
        let plain_ink = title_ink(&layout, "Files");
        let padded_ink = title_ink(&layout, &padded);
        let plain = TitleBarPainter::paint_with_title(&layout, "Files");
        let behind_prefix = TitleBarPainter::paint_with_title(&layout, &padded);
        assert!(
            !plain_ink.is_empty() && behind_prefix.rgba() == plain.rgba(),
            "the {scheme:?} title behind {ZERO_WIDTH_PREFIX_LENGTH} zero-width spaces must be drawn like \"Files\" without elision, found the inked columns {:?} instead of {:?}",
            inked_columns(&padded_ink),
            inked_columns(&plain_ink)
        );
    }
}

#[test]
fn title_is_centred_in_a_bar_wider_than_65535_pixels() {
    let layout = layout(VERY_WIDE_WIDTH, ColourScheme::Light);
    let (start, end) = title_columns(&layout);
    let columns = inked_columns(&title_ink(&layout, "Files"));
    assert!(
        columns.is_some_and(|(first, last)| (first + last + 1).abs_diff(start + end) <= 4),
        "the title must be centred within 2 px in the title columns {start}..{end}, found the inked columns {columns:?}"
    );
}

#[test]
fn title_uses_the_bundled_noto_sans() {
    let font_system = bundled_font_system();
    let database = font_system.db();
    let faces: BTreeSet<(&str, u16)> = database
        .faces()
        .flat_map(|face| {
            let weight = face.weight.0;
            face.families
                .iter()
                .map(move |(family, _)| (family.as_str(), weight))
        })
        .collect();
    assert_eq!(
        (FONT_FAMILY, database.len(), faces),
        (
            "Noto Sans",
            2,
            BTreeSet::from([("Noto Sans", 400), ("Noto Sans", 500)])
        ),
        "the title family, the face count and the (family, weight) pairs of the painter's font database must be those of Noto Sans Regular and Medium"
    );
}
