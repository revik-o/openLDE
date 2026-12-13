use openlde_window_management::Rectangle;
use smithay::desktop::utils::{bbox_from_surface_tree, output_update, with_surfaces_surface_tree};
use smithay::output::Output;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Rectangle as SmithayRectangle, Transform};
use smithay::wayland::compositor::send_surface_state;

use crate::compositor_state::HeadlessState;
use crate::popup_placement::PlacedSurface;

impl HeadlessState {
    pub(crate) fn refresh_surface_outputs(&self) {
        self.shown_surfaces()
            .for_each(|placed| self.tell_outputs(&placed));
        self.outputs
            .placed()
            .for_each(|(output, _)| output.cleanup());
    }

    pub(crate) fn shown_surfaces(&self) -> impl Iterator<Item = PlacedSurface> + '_ {
        let cursor = self
            .cursor
            .surface()
            .zip(self.pointer_location)
            .map(|(surface, location)| (surface, location.to_i32_round().into()));
        self.windows.placed_top_to_bottom().chain(cursor)
    }

    pub(crate) fn presenting_output(&self, (surface, origin): &PlacedSurface) -> Option<&Output> {
        let bounds = bbox_from_surface_tree(surface, *origin);
        self.outputs
            .placed()
            .filter_map(|(output, area)| {
                let covered = relative_to(area, (0, 0)).intersection(bounds)?.size;
                Some((output, covered.w.saturating_mul(covered.h)))
            })
            .max_by_key(|(_, covered)| *covered)
            .map(|(output, _)| output)
            .or_else(|| self.outputs.primary_output())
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
