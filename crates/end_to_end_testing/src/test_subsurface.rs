use wayland_client::protocol::wl_subsurface::WlSubsurface;

use crate::test_surface::TestSurface;

#[derive(Debug)]
pub struct TestSubsurface {
    pub(crate) surface: TestSurface,
    pub(crate) role: WlSubsurface,
}

impl TestSubsurface {
    pub fn surface(&self) -> &TestSurface {
        &self.surface
    }

    pub fn set_position(&self, position: (i32, i32)) {
        let (x, y) = position;
        self.role.set_position(x, y);
    }
}
