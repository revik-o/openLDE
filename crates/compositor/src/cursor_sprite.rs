use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::memory::{
    MemoryRenderBuffer, MemoryRenderBufferRenderElement,
};
use smithay::backend::renderer::{ImportMem, Renderer};
use smithay::utils::{Logical, Point, Transform};
use xcursor::parser::Image;

const BYTES_PER_PIXEL: i32 = 4;

pub(crate) struct CursorSprite {
    buffer: MemoryRenderBuffer,
    hotspot: Point<i32, Logical>,
}

impl CursorSprite {
    pub(crate) fn from_image(image: &Image, buffer_scale: i32) -> Option<Self> {
        let width = i32::try_from(image.width).ok()?;
        let height = i32::try_from(image.height).ok()?;
        let expected = width.checked_mul(height)?.checked_mul(BYTES_PER_PIXEL)?;
        let long_enough =
            usize::try_from(expected).is_ok_and(|length| image.pixels_rgba.len() >= length);
        let divisor = buffer_scale.max(1);
        let hotspot = Point::from((
            i32::try_from(image.xhot).ok()? / divisor,
            i32::try_from(image.yhot).ok()? / divisor,
        ));
        long_enough.then(|| Self {
            buffer: MemoryRenderBuffer::from_slice(
                &image.pixels_rgba,
                Fourcc::Abgr8888,
                (width, height),
                divisor,
                Transform::Normal,
                None,
            ),
            hotspot,
        })
    }

    pub(crate) fn element<Backend>(
        &self,
        renderer: &mut Backend,
        (location, scale): (Point<f64, Logical>, f64),
    ) -> Option<MemoryRenderBufferRenderElement<Backend>>
    where
        Backend: Renderer + ImportMem,
        Backend::TextureId: Send + Clone + 'static,
    {
        let origin = (location - self.hotspot.to_f64()).to_physical(scale);
        MemoryRenderBufferRenderElement::from_buffer(
            renderer,
            origin,
            &self.buffer,
            None,
            None,
            None,
            Kind::Unspecified,
        )
        .ok()
    }
}
