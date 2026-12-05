use bon::Builder;
use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::pixman::{PixmanMapping, PixmanRenderer, PixmanTarget};
use smithay::backend::renderer::{Bind, Color32F, ExportMem, Frame, Offscreen, Renderer};
use smithay::reexports::pixman::Image;
use smithay::utils::{Buffer, Rectangle, Size, Transform};

use crate::{CapturedFrame, CompositorError, HeadlessOutput};

const RGBA_BYTE_ORDER: Fourcc = Fourcc::Abgr8888;
const MAXIMUM_EDGE: i32 = 16_384;

#[derive(Builder)]
pub(crate) struct OffscreenOutput {
    output: HeadlessOutput,
    background_colour: [u8; 4],
}

impl OffscreenOutput {
    pub(crate) fn render(&self) -> Result<CapturedFrame, CompositorError> {
        let size = self.size()?;
        let mut renderer = PixmanRenderer::new().map_err(|_| CompositorError::Unavailable)?;
        let mapping = self.drawn_copy(&mut renderer, size)?;
        let mapped = renderer
            .map_texture(&mapping)
            .map_err(|_| CompositorError::Unavailable)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(mapped.len())
            .map_err(|_| CompositorError::Unavailable)?;
        pixels.extend_from_slice(mapped);
        Ok(CapturedFrame::builder()
            .width(self.output.width)
            .height(self.output.height)
            .pixels(pixels)
            .build())
    }

    fn drawn_copy(
        &self,
        renderer: &mut PixmanRenderer,
        size: Size<i32, Buffer>,
    ) -> Result<PixmanMapping, CompositorError> {
        let mut image: Image<'static, 'static> = renderer
            .create_buffer(RGBA_BYTE_ORDER, size)
            .map_err(|_| CompositorError::Unavailable)?;
        let mut target = renderer
            .bind(&mut image)
            .map_err(|_| CompositorError::Unavailable)?;
        self.draw(renderer, &mut target)?;
        renderer
            .copy_framebuffer(&target, Rectangle::from_size(size), RGBA_BYTE_ORDER)
            .map_err(|_| CompositorError::Unavailable)
    }

    fn size<Kind>(&self) -> Result<Size<i32, Kind>, CompositorError> {
        let signed = |length: u32| {
            i32::try_from(length)
                .ok()
                .filter(|signed_length| (1..=MAXIMUM_EDGE).contains(signed_length))
                .ok_or(CompositorError::Unavailable)
        };
        Ok(Size::from((
            signed(self.output.width)?,
            signed(self.output.height)?,
        )))
    }

    fn draw(
        &self,
        renderer: &mut PixmanRenderer,
        target: &mut PixmanTarget<'_>,
    ) -> Result<(), CompositorError> {
        let size = self.size()?;
        let colour = Color32F::from(
            self.background_colour
                .map(|channel| f32::from(channel) / f32::from(u8::MAX)),
        );
        let mut frame = renderer
            .render(target, size, Transform::Normal)
            .map_err(|_| CompositorError::Unavailable)?;
        frame
            .clear(colour, &[Rectangle::from_size(size)])
            .map_err(|_| CompositorError::Unavailable)?;
        frame
            .finish()
            .map_err(|_| CompositorError::Unavailable)?
            .wait()
            .map_err(|_| CompositorError::Unavailable)
    }
}
