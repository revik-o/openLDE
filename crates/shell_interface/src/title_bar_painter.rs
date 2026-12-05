use openlde_theme::Colour;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::{ShellImage, TitleBarLayout, TitleBarPart};

pub struct TitleBarPainter;

impl TitleBarPainter {
    pub fn paint(layout: &TitleBarLayout) -> ShellImage {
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
        let size =
            scalar(layout.tokens().button_glyph_size()) - layout.tokens().button_glyph_stroke();
        if let Some(path) = glyph_path(part, centre, size) {
            let stroke = Stroke {
                width: layout.tokens().button_glyph_stroke(),
                ..Stroke::default()
            };
            canvas.stroke_path(
                &path,
                &paint_for(layout.tokens().button_glyph()),
                &stroke,
                Transform::identity(),
                None,
            );
        }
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
