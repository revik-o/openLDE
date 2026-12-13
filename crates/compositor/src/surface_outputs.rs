use openlde_window_management::Rectangle;
use smithay::desktop::utils::{bbox_from_surface_tree, output_update, with_surfaces_surface_tree};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Rectangle as SmithayRectangle, Transform};
use smithay::wayland::compositor::send_surface_state;

use crate::compositor_state::HeadlessState;
use crate::popup_placement::PlacedSurface;

impl HeadlessState {
    pub(crate) fn refresh_surface_outputs(&self) {
        let cursor = self
            .cursor
            .surface()
            .zip(self.pointer_location)
            .map(|(surface, location)| (surface, location.to_i32_round().into()));
        self.windows
            .placed_top_to_bottom()
            .chain(cursor)
            .for_each(|placed| self.tell_outputs(&placed));
        self.outputs
            .placed()
            .for_each(|(output, _)| output.cleanup());
    }

    pub(crate) fn leave_outputs(&self, surface: &WlSurface) {
        self.outputs
            .placed()
            .for_each(|(output, _)| output_update(output, None, surface));
    }

    fn tell_outputs(&self, (surface, origin): &PlacedSurface) {
        self.outputs.placed().for_each(|(output, area)| {
            output_update(output, Some(relative_to(area, *origin)), surface);
        });
        let bounds = bbox_from_surface_tree(surface, *origin);
        let whole_scale = self
            .outputs
            .placed()
            .filter(|(_, area)| relative_to(*area, (0, 0)).overlaps(bounds))
            .map(|(output, _)| output.current_scale().integer_scale())
            .max();
        if let Some(scale) = whole_scale {
            with_surfaces_surface_tree(surface, |tree_surface, data| {
                send_surface_state(tree_surface, data, scale, Transform::Normal);
            });
        }
    }
}

fn relative_to(area: Rectangle, (x, y): (i32, i32)) -> SmithayRectangle<i32, Logical> {
    SmithayRectangle::new(
        (area.x.saturating_sub(x), area.y.saturating_sub(y)).into(),
        (area.width, area.height).into(),
    )
}
