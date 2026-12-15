use openlde_window_management::{Rectangle, Size};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::SurfaceCachedState;

use crate::resize_edges::ResizeEdges;
use crate::xdg_shell_handler::{LARGEST_SIDE, committed_size};

pub(super) fn window_size(surface: &WlSurface) -> Option<Size> {
    let geometry = committed_state(surface).geometry;
    let bounded = |length: i32| length.clamp(1, LARGEST_SIDE);
    geometry
        .map(|geometry| Size::new(bounded(geometry.size.w), bounded(geometry.size.h)))
        .or_else(|| committed_size(surface))
}

fn committed_state(surface: &WlSurface) -> SurfaceCachedState {
    with_states(surface, |states| {
        *states.cached_state.get::<SurfaceCachedState>().current()
    })
}

pub(super) fn room(
    current: Size,
    frame: Rectangle,
    (edges, bounds): (ResizeEdges, Rectangle),
) -> Size {
    let free = |(start, length): (i32, i32), (first, available): (i32, i32), direction: i32| {
        let gap = if direction < 0 {
            start.saturating_sub(first)
        } else {
            first
                .saturating_add(available)
                .saturating_sub(start.saturating_add(length))
        };
        gap.max(0)
    };
    let horizontal = free(
        (frame.x, frame.width),
        (bounds.x, bounds.width),
        edges.horizontal,
    );
    let vertical = free(
        (frame.y, frame.height),
        (bounds.y, bounds.height),
        edges.vertical,
    );
    Size::new(
        current.width.saturating_add(horizontal),
        current.height.saturating_add(vertical),
    )
}

pub(super) fn limited(
    surface: &WlSurface,
    (edges, wanted): (ResizeEdges, Size),
    (current, room): (Size, Size),
) -> Size {
    let committed = committed_state(surface);
    let (minimum, maximum) = (committed.min_size, committed.max_size);
    let along = |direction: i32, moving: (i32, i32), held: i32| {
        if direction == 0 {
            (held, LARGEST_SIDE)
        } else {
            moving
        }
    };
    let side = |(wanted, room): (i32, i32), (minimum, maximum): (i32, i32)| {
        let maximum = if maximum > 0 { maximum } else { LARGEST_SIDE };
        wanted
            .min(maximum.min(room))
            .max(minimum.clamp(1, LARGEST_SIDE))
    };
    let width = along(edges.horizontal, (wanted.width, room.width), current.width);
    let height = along(edges.vertical, (wanted.height, room.height), current.height);
    Size::new(
        side(width, (minimum.w, maximum.w)),
        side(height, (minimum.h, maximum.h)),
    )
}
