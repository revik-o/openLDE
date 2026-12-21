use openlde_window_management::Rectangle;
use smithay::backend::renderer::utils::RendererSurfaceStateUserData;
use smithay::desktop::utils::{bbox_from_surface_tree, output_update, with_surfaces_surface_tree};
use smithay::output::Output;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Physical, Point, Rectangle as SmithayRectangle, Transform};
use smithay::wayland::compositor::{
    SurfaceData, TraversalAction, send_surface_state, with_surface_tree_downward,
};

use crate::compositor_state::HeadlessState;
use crate::pointer_cursor::{cursor_origin, cursor_pixel_origin};
use crate::popup_placement::PlacedSurface;

type PointedSurface = (WlSurface, Point<f64, Logical>);
type DrawnSurface = (WlSurface, Option<SmithayRectangle<i32, Physical>>);
type PlacedPixels = (Point<f64, Physical>, SmithayRectangle<i32, Physical>);

impl HeadlessState {
    pub(crate) fn refresh_surface_outputs(&mut self) {
        self.leave_former_cursor_surfaces();
        self.windows
            .placed_top_to_bottom()
            .for_each(|(surface, origin)| {
                self.tell_outputs(&surface, |_, area| Some(relative_to(area, origin)));
            });
        if let Some(cursor) = self.pointed_cursor() {
            self.tell_cursor_outputs(&cursor);
        }
        self.outputs
            .placed()
            .for_each(|(output, _)| output.cleanup());
    }

    pub(crate) fn shown_surfaces(&self) -> impl Iterator<Item = PlacedSurface> + '_ {
        let cursor = self.pointed_cursor().map(|(surface, location)| {
            let origin = cursor_origin(&surface, location).to_i32_round().into();
            (surface, origin)
        });
        self.windows.placed_top_to_bottom().chain(cursor)
    }

    pub(crate) fn presenting_output(&self, placed: &PlacedSurface) -> Option<&Output> {
        let chosen = if self.is_pointed_cursor(&placed.0) {
            self.pointer_output()
        } else {
            self.most_covering_output(placed)
        };
        chosen.or_else(|| self.outputs.primary_output())
    }

    pub(crate) fn cursor_takes_feedback(
        &self,
        placed: &PlacedSurface,
        output: &Output,
    ) -> Option<bool> {
        self.is_pointed_cursor(&placed.0)
            .then(|| self.presenting_output(placed) == Some(output))
    }

    pub(crate) fn leave_outputs(&self, surface: &WlSurface) {
        self.outputs
            .placed()
            .for_each(|(output, _)| output_update(output, None, surface));
    }

    fn pointed_cursor(&self) -> Option<PointedSurface> {
        self.cursor.surface().zip(self.pointer_location)
    }

    pub(crate) fn is_pointed_cursor(&self, surface: &WlSurface) -> bool {
        self.pointed_cursor()
            .is_some_and(|(cursor, _)| cursor == *surface)
    }

    pub(crate) fn may_show_elsewhere(&self, placed: &PlacedSurface, output: &Output) -> bool {
        let surfaces = tree_surfaces(&placed.0);
        self.outputs
            .placed()
            .filter(|(other, _)| *other != output)
            .filter_map(|(other, area)| Some((self.outputs.identifier_of(other)?, area)))
            .any(|(identifier, area)| {
                self.headless_screens
                    .shown
                    .may_show(identifier, &surfaces)
                    .unwrap_or_else(|| window_area_on(placed, area).is_some())
            })
    }

    fn pointer_output(&self) -> Option<&Output> {
        let location = self.pointer_location?;
        self.output_containing(location)
            .or_else(|| self.output_containing(self.outputs.clamp(location)?))
    }

    fn output_containing(&self, location: Point<f64, Logical>) -> Option<&Output> {
        self.outputs
            .placed()
            .find(|(_, area)| relative_to(*area, (0, 0)).to_f64().contains(location))
            .map(|(output, _)| output)
    }

    fn most_covering_output(&self, placed: &PlacedSurface) -> Option<&Output> {
        self.outputs
            .placed()
            .filter_map(|(output, area)| Some((output, window_area_on(placed, area)?)))
            .max_by_key(|(_, covered)| *covered)
            .map(|(output, _)| output)
    }

    fn leave_former_cursor_surfaces(&mut self) {
        let tree = self
            .pointed_cursor()
            .map(|(root, _)| tree_surfaces(&root))
            .unwrap_or_default();
        self.cursor
            .replace_surfaces_given_outputs(tree.clone())
            .iter()
            .filter(|surface| !tree.contains(surface))
            .for_each(|surface| self.leave_outputs(surface));
    }

    fn tell_outputs(
        &self,
        surface: &WlSurface,
        area_seen_from: impl Fn(&Output, Rectangle) -> Option<SmithayRectangle<i32, Logical>>,
    ) {
        let bounds = bbox_from_surface_tree(surface, (0, 0));
        let whole_scale = self
            .outputs
            .placed()
            .map(|(output, area)| (output, area_seen_from(output, area)))
            .inspect(|(output, seen)| output_update(output, *seen, surface))
            .filter(|(_, seen)| seen.is_some_and(|seen| seen.overlaps(bounds)))
            .map(|(output, _)| output.current_scale().integer_scale())
            .max();
        prefer_scale(surface, whole_scale);
    }

    fn tell_cursor_outputs(&self, cursor: &PointedSurface) {
        let whole_scale = self
            .outputs
            .placed()
            .filter_map(|(output, area)| {
                let drawn = cursor_pixels_on(cursor, (output, area));
                drawn
                    .iter()
                    .for_each(|(surface, pixels)| enter_or_leave(output, surface, *pixels));
                drawn
                    .iter()
                    .any(|(_, pixels)| *pixels > 0)
                    .then(|| output.current_scale().integer_scale())
            })
            .max();
        prefer_scale(&cursor.0, whole_scale);
    }
}

fn tree_surfaces(root: &WlSurface) -> Vec<WlSurface> {
    let mut surfaces = Vec::new();
    with_surfaces_surface_tree(root, |surface, _| surfaces.push(surface.clone()));
    surfaces
}

fn prefer_scale(surface: &WlSurface, whole_scale: Option<i32>) {
    if let Some(scale) = whole_scale {
        with_surfaces_surface_tree(surface, |tree_surface, data| {
            send_surface_state(tree_surface, data, scale, Transform::Normal);
        });
    }
}

fn enter_or_leave(output: &Output, surface: &WlSurface, pixels: i32) {
    if pixels > 0 {
        output.enter(surface);
    } else {
        output.leave(surface);
    }
}

fn cursor_pixels_on(
    (surface, location): &PointedSurface,
    (output, area): (&Output, Rectangle),
) -> Vec<(WlSurface, i32)> {
    let scale = output.current_scale().fractional_scale();
    let screen: Point<i32, Physical> = Point::<i32, Logical>::from((area.x, area.y))
        .to_f64()
        .to_physical(scale)
        .to_i32_round();
    let origin = cursor_pixel_origin(surface, *location, scale) - screen;
    let shown = output
        .current_mode()
        .map(|mode| SmithayRectangle::from_size(mode.size));
    let pixels = |drawn: SmithayRectangle<i32, Physical>| {
        shown
            .and_then(|shown| shown.intersection(drawn))
            .map_or(0, |part| part.size.w.saturating_mul(part.size.h))
    };
    drawn_surfaces(surface, (origin, scale))
        .into_iter()
        .map(|(tree_surface, drawn)| (tree_surface, drawn.map_or(0, pixels)))
        .collect()
}

fn drawn_surfaces(
    root: &WlSurface,
    (origin, scale): (Point<i32, Physical>, f64),
) -> Vec<DrawnSurface> {
    let mut drawn = Vec::new();
    with_surface_tree_downward(
        root,
        Some(origin.to_f64()),
        |_, states, parent| {
            let placed = parent.and_then(|parent| drawn_surface(states, (parent, scale)));
            TraversalAction::DoChildren(placed.map(|(location, _)| location))
        },
        |surface, states, parent| {
            let placed = parent.and_then(|parent| drawn_surface(states, (parent, scale)));
            drawn.push((surface.clone(), placed.map(|(_, rectangle)| rectangle)));
        },
        |_, _, _| true,
    );
    drawn
}

fn drawn_surface(
    states: &SurfaceData,
    (parent, scale): (Point<f64, Physical>, f64),
) -> Option<PlacedPixels> {
    let data = states.data_map.get::<RendererSurfaceStateUserData>()?;
    let view = data.lock().ok()?.view()?;
    let location = parent + view.offset.to_f64().to_physical(scale);
    let end = location + view.dst.to_f64().to_physical(scale).to_point();
    let rectangle = SmithayRectangle::from_extremities(location.to_i32_round(), end.to_i32_round());
    Some((location, rectangle))
}

fn window_area_on((surface, origin): &PlacedSurface, area: Rectangle) -> Option<i32> {
    let bounds = bbox_from_surface_tree(surface, *origin);
    let covered = relative_to(area, (0, 0)).intersection(bounds)?.size;
    Some(covered.w.saturating_mul(covered.h))
}

fn relative_to(area: Rectangle, (x, y): (i32, i32)) -> SmithayRectangle<i32, Logical> {
    SmithayRectangle::new(
        (area.x.saturating_sub(x), area.y.saturating_sub(y)).into(),
        (area.width, area.height).into(),
    )
}
