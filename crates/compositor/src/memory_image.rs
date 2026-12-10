use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::memory::{
    MemoryRenderBuffer, MemoryRenderBufferRenderElement,
};
use smithay::backend::renderer::{ImportMem, Renderer};
use smithay::utils::{Physical, Point, Transform};

pub(crate) fn rgba_buffer(pixels: &[u8], size: (i32, i32), scale: i32) -> MemoryRenderBuffer {
    memory_buffer((pixels, Fourcc::Abgr8888), size, scale)
}

pub(crate) fn bgra_buffer(pixels: &[u8], size: (i32, i32), scale: i32) -> MemoryRenderBuffer {
    memory_buffer((pixels, Fourcc::Argb8888), size, scale)
}

fn memory_buffer(
    (pixels, format): (&[u8], Fourcc),
    size: (i32, i32),
    scale: i32,
) -> MemoryRenderBuffer {
    MemoryRenderBuffer::from_slice(pixels, format, size, scale, Transform::Normal, None)
}

pub(crate) fn memory_element<Backend>(
    renderer: &mut Backend,
    location: Point<f64, Physical>,
    buffer: &MemoryRenderBuffer,
) -> Option<MemoryRenderBufferRenderElement<Backend>>
where
    Backend: Renderer + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    MemoryRenderBufferRenderElement::from_buffer(
        renderer,
        location,
        buffer,
        None,
        None,
        None,
        Kind::Unspecified,
    )
    .ok()
}
