use openlde_shell_interface::{ShellImage, TitleBarLayout, TitleBarPainter, TitleBarPart};
use openlde_theme::{Colour, ColourScheme, TitleBarTokens};
use proptest::prelude::{any, prop_assert_eq, proptest};

const LIGHT_TEXT_PRIMARY_AND_ICON_STRONG: [u8; 4] = [52, 64, 84, 255];
const LIGHT_TEXT_SECONDARY: [u8; 4] = [98, 110, 128, 255];
const LIGHT_ICON_DEFAULT: [u8; 4] = [102, 113, 133, 255];
const DARK_TEXT_PRIMARY_AND_ICON_STRONG: [u8; 4] = [232, 236, 243, 255];
const DARK_TEXT_SECONDARY: [u8; 4] = [163, 173, 189, 255];
const DARK_ICON_DEFAULT: [u8; 4] = [180, 189, 204, 255];

fn layout(window_width: u32, tokens: TitleBarTokens) -> TitleBarLayout {
    TitleBarLayout::builder()
        .window_width(window_width)
        .tokens(tokens)
        .build()
}

fn expected_bounds(window_width: u32, tokens: TitleBarTokens, offset: u32) -> (i32, i32, u32, u32) {
    let diameter = tokens.button_diameter();
    let left = window_width - tokens.height() / 2 - diameter / 2 - offset * tokens.button_spacing();
    let top = (tokens.height() - diameter) / 2;
    (left.cast_signed(), top.cast_signed(), diameter, diameter)
}

#[test]
fn buttons_are_right_aligned_as_minimize_maximize_close() {
    for scheme in [ColourScheme::Light, ColourScheme::Dark] {
        let tokens = TitleBarTokens::for_scheme(scheme);
        let layout = layout(900, tokens);
        for (part, offset) in [
            (TitleBarPart::Minimize, 2),
            (TitleBarPart::Maximize, 1),
            (TitleBarPart::Close, 0),
        ] {
            assert_eq!(
                layout.button_bounds(part),
                Some(expected_bounds(900, tokens, offset)),
                "{part:?} must have the token-sized bounds at its right-aligned position"
            );
        }
    }
}

proptest! {
    #[test]
    fn points_outside_buttons_hit_the_drag_area(window_width in 120_u32..=4000, dark in any::<bool>()) {
        let scheme = if dark { ColourScheme::Dark } else { ColourScheme::Light };
        let tokens = TitleBarTokens::for_scheme(scheme);
        let layout = layout(window_width, tokens);
        let buttons = [
            (TitleBarPart::Minimize, expected_bounds(window_width, tokens, 2)),
            (TitleBarPart::Maximize, expected_bounds(window_width, tokens, 1)),
            (TitleBarPart::Close, expected_bounds(window_width, tokens, 0)),
        ];
        for horizontal in 0..window_width.cast_signed() {
            for vertical in 0..tokens.height().cast_signed() {
                let expected = buttons.iter().find(|(_, (left, top, width, height))| {
                    horizontal >= *left && horizontal < *left + width.cast_signed()
                        && vertical >= *top && vertical < *top + height.cast_signed()
                }).map_or(TitleBarPart::DragArea, |(part, _)| *part);
                prop_assert_eq!(layout.part_at(horizontal, vertical), Some(expected),
                    "point ({}, {}) in a bar of width {} must hit {:?}", horizontal, vertical, window_width, expected);
            }
        }
    }
}

fn distance([red, green, blue, _]: [u8; 4], background: Colour) -> u32 {
    u32::from(red.abs_diff(background.red()))
        + u32::from(green.abs_diff(background.green()))
        + u32::from(blue.abs_diff(background.blue()))
}

fn strongest_ink(
    image: &ShellImage,
    (left, top, width, height): (i32, i32, u32, u32),
    background: Colour,
) -> Option<[u8; 4]> {
    let (pixels, _) = image.rgba().as_chunks::<4>();
    (top..top + height.cast_signed())
        .flat_map(|row| (left..left + width.cast_signed()).map(move |column| (column, row)))
        .filter_map(|(column, row)| {
            let index = row.cast_unsigned() * image.width() + column.cast_unsigned();
            pixels.get(usize::try_from(index).ok()?).copied()
        })
        .filter(|[_, _, _, alpha]| *alpha == u8::MAX)
        .max_by_key(|pixel| distance(*pixel, background))
}

fn title_and_glyph_inks(scheme: ColourScheme, active: bool) -> [Option<[u8; 4]>; 2] {
    let tokens = TitleBarTokens::for_scheme(scheme);
    let layout = TitleBarLayout::builder()
        .window_width(480)
        .tokens(tokens)
        .active(active)
        .build();
    let image = TitleBarPainter::paint_with_title(&layout, "Hill");
    let title = strongest_ink(&image, layout.title_bounds(), tokens.background());
    let glyph = layout
        .button_bounds(TitleBarPart::Maximize)
        .and_then(|bounds| strongest_ink(&image, bounds, tokens.background()));
    [title, glyph]
}

#[test]
fn inactive_title_bar_has_a_dimmed_title_and_buttons() {
    let painted = [ColourScheme::Light, ColourScheme::Dark]
        .map(|scheme| [true, false].map(|active| title_and_glyph_inks(scheme, active)));

    let light = [
        [LIGHT_TEXT_PRIMARY_AND_ICON_STRONG; 2],
        [LIGHT_TEXT_SECONDARY, LIGHT_ICON_DEFAULT],
    ];
    let dark = [
        [DARK_TEXT_PRIMARY_AND_ICON_STRONG; 2],
        [DARK_TEXT_SECONDARY, DARK_ICON_DEFAULT],
    ];
    assert_eq!(
        painted,
        [light, dark].map(|scheme| scheme.map(|bar| bar.map(Some))),
        "[title, glyph] inks of [active, inactive] bars in [light, dark]: an active bar must use text/primary and icon/strong, an inactive bar text/secondary and icon/default"
    );
}
