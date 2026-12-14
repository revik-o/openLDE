use wayland_client::protocol::wl_surface::WlSurface;

use crate::rectangle::Rectangle;
use crate::surface_viewport::SurfaceViewport;
use crate::test_client_error::TestClientError;

#[derive(Debug)]
pub struct TestSurface {
    pub(crate) surface: WlSurface,
    pub(crate) viewport: SurfaceViewport,
}

impl TestSurface {
    pub fn commit(&self) {
        self.surface.commit();
    }

    pub fn set_viewport_destination(
        &self,
        (width, height): (u32, u32),
    ) -> Result<(), TestClientError> {
        let signed = |length| i32::try_from(length).map_err(|_| TestClientError::InvalidDimensions);
        let (width, height) = (signed(width)?, signed(height)?);
        self.viewport
            .for_surface(&self.surface)?
            .set_destination(width, height);
        Ok(())
    }

    pub fn set_viewport_source(&self, source: Rectangle) -> Result<(), TestClientError> {
        let (x, y, width, height) = source.to_wire();
        self.viewport.for_surface(&self.surface)?.set_source(
            f64::from(x),
            f64::from(y),
            f64::from(width),
            f64::from(height),
        );
        Ok(())
    }
}
