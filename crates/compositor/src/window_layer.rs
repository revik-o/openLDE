use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use crate::popup_placement::PlacedSurface;

pub(crate) enum WindowLayer {
    Surface(WlSurface, (i32, i32)),
    TitleBar(WindowIdentifier, Rectangle),
}

impl WindowLayer {
    pub(crate) fn surface(self) -> Option<PlacedSurface> {
        match self {
            Self::Surface(surface, origin) => Some((surface, origin)),
            Self::TitleBar(..) => None,
        }
    }
}
