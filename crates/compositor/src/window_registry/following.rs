use openlde_window_management::{Rectangle, Size, WindowIdentifier};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

use super::WindowRegistry;
use super::pending_resize::anchored_frame;
use crate::frame_bounds::{framed_height, inside};

type Committed = (Size, Option<Rectangle>);

impl WindowRegistry {
    pub(crate) fn follow_commit(&mut self, surface: &WlSurface, committed: Committed) -> bool {
        let Some(identifier) = self.identifier_of(surface) else {
            return false;
        };
        let decoration_changed = self.follow_decoration(identifier);
        let resized = self.follow_size(identifier, committed);
        self.advance_resize(identifier, committed.1);
        decoration_changed || resized
    }

    fn follow_size(&mut self, identifier: WindowIdentifier, (content, bounds): Committed) -> bool {
        let Some(frame) = self.resizable_frame(identifier) else {
            return false;
        };
        let height = framed_height(content.height, self.title_bar_height(identifier));
        let size = Size::new(content.width, height);
        let anchor = self
            .toplevels
            .get_mut(&identifier)
            .and_then(|listed| listed.resize.as_mut())
            .and_then(|resize| resize.answer_within(bounds));
        let unanchored = Rectangle {
            width: size.width,
            height: size.height,
            ..frame
        };
        let resized = anchor.map_or(unanchored, |((asked, edges), allowed)| {
            let anchored = anchored_frame(asked, size, edges);
            allowed.map_or(anchored, |allowed| inside(anchored, allowed))
        });
        if resized == frame {
            return false;
        }
        if anchor.is_some() {
            self.forget_return_place(identifier);
        }
        self.set_frame(identifier, resized);
        true
    }
}
