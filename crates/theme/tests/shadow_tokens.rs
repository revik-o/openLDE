use openlde_theme::{ColourScheme, Shadow, ShadowTokens};

type Values = ((i32, i32), u32, String);

fn values(shadow: Shadow) -> Values {
    (
        shadow.offset(),
        shadow.blur_radius(),
        format!("{:.2}", shadow.opacity()),
    )
}

fn expected(offset: i32, blur_radius: u32, opacity: &str) -> Values {
    ((0, offset), blur_radius, opacity.to_owned())
}

#[test]
fn focused_shadow_is_larger_and_darker_than_unfocused() {
    let schemes = [ColourScheme::Light, ColourScheme::Dark];

    let seen = schemes.map(|scheme| {
        let tokens = ShadowTokens::for_scheme(scheme);
        (values(tokens.focused()), values(tokens.unfocused()))
    });

    assert_eq!(
        seen,
        [
            (expected(16, 48, "0.45"), expected(6, 24, "0.22")),
            (expected(16, 48, "0.60"), expected(6, 24, "0.35")),
        ],
        "((focused offset, blur radius, opacity), (unfocused the same)) for the light and the dark scheme: the focused shadow must be larger and darker with the first values of ADR-0035"
    );
}
