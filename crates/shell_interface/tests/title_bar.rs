use openlde_shell_interface::{TitleBarLayout, TitleBarPart};
use openlde_theme::{ColourScheme, TitleBarTokens};
use proptest::prelude::{any, prop_assert_eq, proptest};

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
