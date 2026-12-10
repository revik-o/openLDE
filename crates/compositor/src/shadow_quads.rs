use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::memory::MemoryRenderBufferRenderElement;
use smithay::backend::renderer::element::utils::{CropRenderElement, RescaleRenderElement};
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer};
use smithay::utils::{Logical, Physical, Rectangle as SmithayRectangle, Scale, Size};

use crate::corner_mask::CornerMask;
use crate::scene_element::SceneElement;
use crate::shadow_textures::{ShadowTexture, ShadowTextures};

const MIDDLE_QUAD: usize = 4;

type Span = ((i32, i32), (i32, i32));

type Covered = [SmithayRectangle<i32, Physical>];

type Quad = (
    SmithayRectangle<i32, Logical>,
    SmithayRectangle<i32, Physical>,
);

pub(crate) fn shadow_elements<Backend>(
    renderer: &mut Backend,
    textures: &ShadowTextures,
    (window, focused, scale): (&CornerMask, bool, f64),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let Some(texture) = textures.texture(scale, focused) else {
        return Vec::new();
    };
    let covered: Vec<_> = window.solid_areas().collect();
    quads(&texture, window.area())
        .flat_map(|quad| uncovered_elements(renderer, &texture, (quad, &covered, scale)))
        .collect()
}

fn quads(
    texture: &ShadowTexture,
    frame: SmithayRectangle<i32, Physical>,
) -> impl Iterator<Item = Quad> {
    let grown = |start: i32, length: i32, offset: i32| {
        (start + offset - texture.margin, length + 2 * texture.margin)
    };
    let columns = spans(
        grown(frame.loc.x, frame.size.w, texture.offset.x),
        (texture.side, texture.inset),
    );
    let rows = spans(
        grown(frame.loc.y, frame.size.h, texture.offset.y),
        (texture.side, texture.inset),
    );
    rows.into_iter()
        .flat_map(move |row| columns.map(|column| quad(column, row)))
        .enumerate()
        .filter(|(position, (_, destination))| {
            *position != MIDDLE_QUAD && destination.size.w > 0 && destination.size.h > 0
        })
        .map(|(_, quad)| quad)
}

fn spans((start, length): (i32, i32), (side, inset): (i32, i32)) -> [Span; 3] {
    let leading = inset.min(length / 2);
    let trailing = inset.min(length - leading);
    [
        ((0, leading), (start, leading)),
        (
            (inset, side - 2 * inset),
            (start + leading, length - leading - trailing),
        ),
        (
            (side - trailing, trailing),
            (start + length - trailing, trailing),
        ),
    ]
}

fn quad(column: Span, row: Span) -> Quad {
    let ((left, width), (x, stretched_width)) = column;
    let ((top, height), (y, stretched_height)) = row;
    (
        SmithayRectangle::new((left, top).into(), (width, height).into()),
        SmithayRectangle::new((x, y).into(), (stretched_width, stretched_height).into()),
    )
}

fn uncovered_elements<Backend>(
    renderer: &mut Backend,
    texture: &ShadowTexture,
    (quad, covered, scale): (Quad, &Covered, f64),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let (_, destination) = quad;
    destination
        .subtract_rects(covered.iter().copied())
        .into_iter()
        .filter_map(|piece| {
            let element = quad_element(renderer, texture, (quad, scale))?;
            CropRenderElement::from_element(element, scale, piece).map(SceneElement::from)
        })
        .collect()
}

fn quad_element<Backend>(
    renderer: &mut Backend,
    texture: &ShadowTexture,
    ((source, destination), scale): (Quad, f64),
) -> Option<RescaleRenderElement<MemoryRenderBufferRenderElement<Backend>>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let element = MemoryRenderBufferRenderElement::from_buffer(
        renderer,
        destination.loc.to_f64(),
        &texture.buffer,
        None,
        Some(source.to_f64()),
        Some(source.size),
        Kind::Unspecified,
    )
    .ok()?;
    Some(RescaleRenderElement::from_element(
        element,
        destination.loc,
        stretch(source.size, destination.size, scale),
    ))
}

fn stretch(source: Size<i32, Logical>, destination: Size<i32, Physical>, scale: f64) -> Scale<f64> {
    let natural = source.to_f64().to_physical(scale).to_i32_round::<i32>();
    Scale::from((
        f64::from(destination.w) / f64::from(natural.w.max(1)),
        f64::from(destination.h) / f64::from(natural.h.max(1)),
    ))
}
