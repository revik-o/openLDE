use wayland_client::protocol::wl_surface::WlSurface;

#[derive(Debug)]
pub struct TestSurface {
    pub(crate) surface: WlSurface,
}

impl TestSurface {
    pub fn commit(&self) {
        self.surface.commit();
    }
}
