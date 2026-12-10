use openlde_shell_interface::{PaintedImage, ShadowNinePatch};
use openlde_theme::{ColourScheme, Shadow, ShadowTokens};

const ROUND_RADIUS: u32 = 32;
const SHARP_RADIUS: u32 = 0;

fn paint(shadow: Shadow, corner_radius: u32) -> PaintedImage {
    ShadowNinePatch::builder()
        .shadow(shadow)
        .corner_radius(corner_radius)
        .scale(1.0)
        .build()
        .paint()
}

fn alpha(painted: &PaintedImage, (column, row): (u32, u32)) -> Option<u8> {
    let image = painted.image();
    let inside = column < image.width() && row < image.height();
    let index = row
        .checked_mul(image.width())?
        .checked_add(column)?
        .checked_mul(4)?
        .checked_add(3)?;
    let index = usize::try_from(index).ok()?;
    image.rgba().get(index).copied().filter(|_| inside)
}

fn outward_profiles(painted: &PaintedImage, edge: u32) -> Option<Vec<Vec<u8>>> {
    let (width, height) = (painted.image().width(), painted.image().height());
    let (middle_column, middle_row) = (width / 2, height / 2);
    let right = width.checked_sub(1)?;
    let bottom = height.checked_sub(1)?;
    let profile = |position: &dyn Fn(u32) -> (u32, u32)| {
        (0..=edge)
            .rev()
            .map(|distance| alpha(painted, position(distance)))
            .collect::<Option<Vec<u8>>>()
    };
    [
        profile(&|step| (step, middle_row)),
        profile(&|step| (right.saturating_sub(step), middle_row)),
        profile(&|step| (middle_column, step)),
        profile(&|step| (middle_column, bottom.saturating_sub(step))),
        profile(&|step| (step, step)),
    ]
    .into_iter()
    .collect()
}

fn never_rises_and_ends_clear(profiles: &[Vec<u8>]) -> bool {
    profiles.iter().all(|profile| {
        profile.is_sorted_by(|inner, outer| inner >= outer)
            && profile.first().is_some_and(|edge| *edge > 0)
            && profile.last() == Some(&0)
    })
}

fn stretches_as_nine_patch(painted: &PaintedImage, smallest_inset: u32) -> bool {
    let (left, top, right, bottom) = painted.insets();
    let (width, height) = (painted.image().width(), painted.image().height());
    let columns = left..width.saturating_sub(right);
    let rows = top..height.saturating_sub(bottom);
    [left, top, right, bottom]
        .iter()
        .all(|inset| *inset >= smallest_inset)
        && !columns.is_empty()
        && !rows.is_empty()
        && (0..height).all(|row| {
            columns
                .clone()
                .all(|column| alpha(painted, (column, row)) == alpha(painted, (left, row)))
        })
        && (0..width).all(|column| {
            rows.clone()
                .all(|row| alpha(painted, (column, row)) == alpha(painted, (column, top)))
        })
}

fn centre_matches_opacity(painted: &PaintedImage, shadow: Shadow) -> bool {
    let centre = (painted.image().width() / 2, painted.image().height() / 2);
    alpha(painted, centre)
        .is_some_and(|value| (f32::from(value) - shadow.opacity() * 255.0).abs() <= 2.0)
}

#[test]
fn shadow_fades_outward_and_follows_the_corner_radius() {
    let shadow = ShadowTokens::for_scheme(ColourScheme::Light).focused();
    let blur = shadow.blur_radius();

    let round = paint(shadow, ROUND_RADIUS);
    let sharp = paint(shadow, SHARP_RADIUS);
    let corner = (blur, blur);
    let seen = (
        outward_profiles(&round, blur)
            .is_some_and(|profiles| never_rises_and_ends_clear(&profiles)),
        alpha(&round, corner)
            .zip(alpha(&sharp, corner))
            .is_some_and(|(rounded, square)| rounded < square),
        stretches_as_nine_patch(&round, blur + ROUND_RADIUS),
        centre_matches_opacity(&round, shadow),
    );

    assert_eq!(
        seen,
        (true, true, true, true),
        "(alpha never rises from the window edge outward, starts above 0 and is 0 at the blur radius of {blur} px; the corner of a {ROUND_RADIUS} px radius is lighter than a sharp one; the insets leave uniform middle strips to stretch; the centre has the token opacity)"
    );
}
