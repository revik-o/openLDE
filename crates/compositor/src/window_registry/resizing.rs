use openlde_window_management::{Rectangle, Size, WindowIdentifier};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Serial;

use super::pending_resize::PendingResize;
use super::resize_limits::window_size;
use super::{ListedToplevel, WindowRegistry};
use crate::resize_edges::ResizeEdges;
use crate::resize_grab::ResizeTarget;

impl ListedToplevel {
    fn ask_size(&mut self, asked: (ResizeEdges, Size), (shown, bounds): (Rectangle, Rectangle)) {
        let fresh = self.resize.is_none();
        let surface = self.toplevel.wl_surface();
        let Some(mut resize) = self.resize.take().or_else(|| {
            window_size(surface).map(|current| {
                PendingResize::builder()
                    .edges(asked.0)
                    .asked(current)
                    .room(current)
                    .frame(shown)
                    .sent(current)
                    .build()
            })
        }) else {
            return;
        };
        resize.aim(asked, bounds);
        resize.configure_wanted(&self.toplevel);
        self.resize = Some(resize).filter(|resize| !fresh || resize.has_unanswered());
    }
}

impl WindowRegistry {
    pub(crate) fn begin_resize(
        &mut self,
        identifier: WindowIdentifier,
        serial: Serial,
    ) -> Option<Size> {
        self.resizable_frame(identifier)?;
        let listed = self.toplevels.get_mut(&identifier)?;
        if listed.held_with == Some(serial) {
            return None;
        }
        let size = match listed.resize.as_mut() {
            Some(resize) => resize.start_drag(),
            None => window_size(listed.toplevel.wl_surface())?,
        };
        listed.held_with = Some(serial);
        Some(size)
    }

    pub(crate) fn request_size(
        &mut self,
        (identifier, edges): ResizeTarget,
        (asked, bounds): (Size, Rectangle),
    ) {
        let Some(shown) = self.resizable_frame(identifier) else {
            return;
        };
        if let Some(listed) = self.toplevels.get_mut(&identifier) {
            listed.ask_size((edges, asked), (shown, bounds));
        }
    }

    pub(crate) fn finish_resize(&mut self, identifier: WindowIdentifier) {
        let Some(listed) = self.toplevels.get_mut(&identifier) else {
            return;
        };
        listed.held_with = None;
        if let Some(resize) = listed.resize.as_mut() {
            resize.release(&listed.toplevel);
        }
    }

    pub(crate) fn acknowledge_resize(&mut self, surface: &WlSurface, serial: Serial) {
        let resize = self
            .identifier_of(surface)
            .and_then(|identifier| self.toplevels.get_mut(&identifier))
            .and_then(|listed| listed.resize.as_mut());
        if let Some(resize) = resize {
            resize.acknowledge(serial);
        }
    }

    pub(super) fn shift_resize(
        &mut self,
        identifier: WindowIdentifier,
        shift: (Rectangle, Rectangle),
    ) {
        if let Some(resize) = self.resize_of(identifier) {
            resize.shift(shift);
        }
    }

    pub(super) fn move_resize(
        &mut self,
        identifier: WindowIdentifier,
        travel: (Rectangle, Rectangle),
    ) {
        self.shift_resize(identifier, travel);
        if let Some(resize) = self.resize_of(identifier) {
            resize.keep_inside_desktop();
        }
    }

    fn resize_of(&mut self, identifier: WindowIdentifier) -> Option<&mut PendingResize> {
        self.toplevels
            .get_mut(&identifier)
            .and_then(|listed| listed.resize.as_mut())
    }

    pub(super) fn forget_resize(&mut self, identifier: WindowIdentifier) {
        if let Some(listed) = self.toplevels.get_mut(&identifier) {
            listed.resize = None;
        }
    }

    pub(super) fn advance_resize(
        &mut self,
        identifier: WindowIdentifier,
        bounds: Option<Rectangle>,
    ) {
        let frame = self.frame(identifier);
        let Some(listed) = self.toplevels.get_mut(&identifier) else {
            return;
        };
        if let (Some(resize), Some(frame), Some(bounds)) = (listed.resize.as_mut(), frame, bounds) {
            resize.fit(&listed.toplevel, (frame, bounds));
        }
        listed.resize.take_if(|resize| resize.is_over());
        if let Some(resize) = listed.resize.as_mut() {
            resize.follow_answer(&listed.toplevel);
        }
    }
}
