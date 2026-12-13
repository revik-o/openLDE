use cosmic_text::{Color, SwashCache};
use openlde_theme::Colour;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::shell_fonts::bundled_font_system;
use crate::title_text::TitleText;
use crate::{ShellImage, TitleBarLayout, TitleBarPart};

pub struct TitleBarPainter;

impl TitleBarPainter {
    pub fn paint_with_title(layout: &TitleBarLayout, title: &str) -> ShellImage {
        Self::paint_over_background(layout, |canvas| paint_title(canvas, layout, title))
    }

    pub fn paint(layout: &TitleBarLayout) -> ShellImage {
        Self::paint_over_background(layout, |_| {})
    }

    fn paint_over_background(
        layout: &TitleBarLayout,
        paint_content: impl FnOnce(&mut Pixmap),
    ) -> ShellImage {
        let width = layout.window_width();
        let height = layout.tokens().height();
        let mut pixmap = Pixmap::new(width, height);
        if let Some(canvas) = pixmap.as_mut() {
            paint_background(canvas, layout);
            [
                TitleBarPart::Minimize,
                TitleBarPart::Maximize,
                TitleBarPart::Close,
            ]
            .into_iter()
            .for_each(|part| paint_button(canvas, layout, part));
            paint_content(canvas);
        }
        let rgba = pixmap.map_or_else(Vec::new, |canvas| straight_alpha(&canvas));
        ShellImage::builder()
            .width(width)
            .height(height)
            .rgba(rgba)
            .build()
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "pixel geometry uses floating point"
)]
fn scalar(value: u32) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "button positions use floating point"
)]
fn position(value: i32) -> f32 {
    value as f32
}

fn paint_for(colour: Colour) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(colour.red(), colour.green(), colour.blue(), colour.alpha());
    paint.anti_alias = true;
    paint
}

fn paint_background(canvas: &mut Pixmap, layout: &TitleBarLayout) {
    let width = scalar(layout.window_width());
    let height = scalar(layout.tokens().height());
    let radius = scalar(layout.tokens().corner_radius())
        .min(width / 2.0)
        .min(height);
    let handle = radius * 0.5523;
    let mut path = PathBuilder::new();
    path.move_to(0.0, height);
    path.line_to(0.0, radius);
    path.cubic_to(0.0, radius - handle, radius - handle, 0.0, radius, 0.0);
    path.line_to(width - radius, 0.0);
    path.cubic_to(
        width - radius + handle,
        0.0,
        width,
        radius - handle,
        width,
        radius,
    );
    path.line_to(width, height);
    path.close();
    if let Some(shape) = path.finish() {
        canvas.fill_path(
            &shape,
            &paint_for(layout.tokens().background()),
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }
}

fn glyph_path(part: TitleBarPart, centre: (f32, f32), size: f32) -> Option<Path> {
    let (horizontal, vertical) = centre;
    let half = size / 2.0;
    let mut path = PathBuilder::new();
    match part {
        TitleBarPart::Minimize => {
            let (horizontal, vertical) = (horizontal + 0.5, vertical + 0.5);
            path.move_to(horizontal - half, vertical);
            path.line_to(horizontal + half, vertical);
        }
        TitleBarPart::Maximize => {
            path.move_to(horizontal - half, vertical - half);
            path.line_to(horizontal + half, vertical - half);
            path.line_to(horizontal + half, vertical + half);
            path.line_to(horizontal - half, vertical + half);
            path.close();
        }
        TitleBarPart::Close => {
            path.move_to(horizontal - half, vertical - half);
            path.line_to(horizontal + half, vertical + half);
            path.move_to(horizontal + half, vertical - half);
            path.line_to(horizontal - half, vertical + half);
        }
        TitleBarPart::DragArea => return None,
    }
    path.finish()
}

fn paint_button(canvas: &mut Pixmap, layout: &TitleBarLayout, part: TitleBarPart) {
    if let Some((left, top, width, height)) = layout.button_bounds(part) {
        let centre = (
            position(left) + scalar(width) / 2.0,
            position(top) + scalar(height) / 2.0,
        );
        if layout.hovered() == Some(part) {
            paint_hover(
                canvas,
                hover_colour(layout, part),
                (centre, scalar(width) / 2.0),
            );
        }
        let size =
            scalar(layout.tokens().button_glyph_size()) - layout.tokens().button_glyph_stroke();
        if let Some(path) = glyph_path(part, centre, size) {
            let stroke = Stroke {
                width: layout.tokens().button_glyph_stroke(),
                ..Stroke::default()
            };
            let (_, colour) = title_and_glyph_colours(layout);
            canvas.stroke_path(
                &path,
                &paint_for(colour),
                &stroke,
                Transform::identity(),
                None,
            );
        }
    }
}

fn title_and_glyph_colours(layout: &TitleBarLayout) -> (Colour, Colour) {
    let tokens = layout.tokens();
    if layout.active() {
        (tokens.title_text(), tokens.active_button_glyph())
    } else {
        (tokens.inactive_title_text(), tokens.button_glyph())
    }
}

fn hover_colour(layout: &TitleBarLayout, part: TitleBarPart) -> Colour {
    match part {
        TitleBarPart::Close => layout.tokens().close_hover_background(),
        _ => layout.tokens().button_hover_background(),
    }
}

fn paint_hover(canvas: &mut Pixmap, colour: Colour, circle: ((f32, f32), f32)) {
    let ((horizontal, vertical), radius) = circle;
    if let Some(shape) = PathBuilder::from_circle(horizontal, vertical, radius) {
        canvas.fill_path(
            &shape,
            &paint_for(colour),
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }
}

fn paint_title(canvas: &mut Pixmap, layout: &TitleBarLayout, title: &str) {
    let (left, top, width, _) = layout.title_bounds();
    let mut text = TitleText::builder()
        .tokens(layout.tokens())
        .width(scalar(width))
        .font_system(bundled_font_system())
        .build();
    let Some(mut buffer) = text.fitted(title) else {
        return;
    };
    let mut cache = SwashCache::new();
    let top = top.saturating_add(text.capital_centring_shift(&mut cache));
    let (colour, _) = title_and_glyph_colours(layout);
    let base = Color::rgba(colour.red(), colour.green(), colour.blue(), colour.alpha());
    let columns = 0..i64::from(width);
    buffer.draw(
        text.font_system(),
        &mut cache,
        base,
        |column, row, _, _, ink| {
            if columns.contains(&i64::from(column)) {
                let channels = [ink.r(), ink.g(), ink.b(), ink.a()];
                let corner = (left.saturating_add(column), top.saturating_add(row));
                paint_pixel(canvas, corner, Colour::from_rgba(channels));
            }
        },
    );
}

fn paint_pixel(canvas: &mut Pixmap, corner: (i32, i32), colour: Colour) {
    let (column, row) = corner;
    if let Some(pixel) = Rect::from_xywh(position(column), position(row), 1.0, 1.0) {
        canvas.fill_rect(pixel, &paint_for(colour), Transform::identity(), None);
    }
}

fn straight_alpha(canvas: &Pixmap) -> Vec<u8> {
    canvas
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let colour = pixel.demultiply();
            [colour.red(), colour.green(), colour.blue(), colour.alpha()]
        })
        .collect()
}
