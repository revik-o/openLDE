use bon::Builder;
use smithay::backend::renderer::element::memory::{
    MemoryRenderBuffer, MemoryRenderBufferRenderElement,
};
use smithay::backend::renderer::{ImportMem, Renderer};
use smithay::utils::Logical;
use smithay::utils::{Point, Size};
use xcursor::parser::Image;

use crate::memory_image::{bgra_buffer, memory_element, scaled_memory_element};

const BYTES_PER_PIXEL: i32 = 4;

#[derive(Builder)]
pub(crate) struct CursorSprite {
    buffer: MemoryRenderBuffer,
    hotspot: Point<i32, Logical>,
    extent: Size<i32, Logical>,
    nominal_size: u32,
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
        long_enough.then(|| {
            Self::builder()
                .buffer(bgra_buffer(&image.pixels_rgba, (width, height), divisor))
                .hotspot(hotspot)
                .extent(Size::from((width / divisor, height / divisor)))
                .nominal_size(image.size)
                .build()
        })
    }

    pub(crate) fn nominal_size(&self) -> u32 {
        self.nominal_size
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
        memory_element(renderer, origin, &self.buffer)
    }

    pub(crate) fn scaled_element<Backend>(
        &self,
        renderer: &mut Backend,
        (location, scale, edge): (Point<f64, Logical>, f64, i32),
    ) -> Option<MemoryRenderBufferRenderElement<Backend>>
    where
        Backend: Renderer + ImportMem,
        Backend::TextureId: Send + Clone + 'static,
    {
        let factor = f64::from(edge) / f64::from(self.nominal_size.max(1));
        let hotspot = Point::<f64, Logical>::from((
            f64::from(self.hotspot.x) * factor,
            f64::from(self.hotspot.y) * factor,
        ));
        let size = Size::<f64, Logical>::from((
            f64::from(self.extent.w) * factor,
            f64::from(self.extent.h) * factor,
        ))
        .to_i32_round();
        let origin = (location - hotspot).to_physical(scale);
        scaled_memory_element(renderer, &self.buffer, (origin, self.extent, size))
    }
}
