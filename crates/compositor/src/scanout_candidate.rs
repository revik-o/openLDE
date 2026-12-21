use openlde_window_management::{OutputIdentifier, Rectangle, WindowIdentifier};
use smithay::backend::renderer::BufferType;
use std::mem::replace;

use smithay::backend::drm::compositor::FrameFlags;
use smithay::backend::renderer::buffer_type;
use smithay::backend::renderer::utils::{RendererSurfaceState, with_renderer_surface_state};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Rectangle as SmithayRectangle, Size};
use smithay::wayland::compositor::get_children;

use tracing::debug;

use crate::compositor_state::HeadlessState;
use crate::physical_area::physical_area;
use crate::popup_placement::PlacedSurface;
use crate::screen_bounds::ScreenBounds;
use crate::window_layer::WindowLayer;
use crate::window_registry::WindowRegistry;

pub(crate) fn scanout_candidate(
    windows: &WindowRegistry,
    bounds: ScreenBounds,
) -> Option<WindowIdentifier> {
    let screen = bounds.logical_frame();
    windows
        .layers_top_to_bottom()
        .find(|layer| layer.area().is_some_and(|area| overlaps(area, screen)))
        .and_then(WindowLayer::fullscreen)
        .filter(|(placed, frame)| scans_out(placed, *frame, bounds))
        .and_then(|((surface, _), _)| windows.identifier_of(&surface))
}

pub(crate) fn scanout_flags(
    windows: &WindowRegistry,
    bounds: ScreenBounds,
    announced: &mut Option<WindowIdentifier>,
) -> FrameFlags {
    let candidate = scanout_candidate(windows, bounds);
    if replace(announced, candidate) != candidate {
        debug!(
            candidate = ?candidate.and_then(|identifier| windows.title_of(identifier)),
            "primary plane candidate changed"
        );
    }
    candidate.map_or(FrameFlags::DEFAULT, |_| {
        FrameFlags::DEFAULT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY
    })
}

impl HeadlessState {
    pub(crate) fn scanout_candidate_title(&self, identifier: OutputIdentifier) -> Option<String> {
        let (origin, size, scale) = self.screen_area(identifier)?;
        let bounds = ScreenBounds::builder()
            .origin(origin)
            .size(size)
            .scale(scale)
            .build();
        let candidate = scanout_candidate(&self.windows, bounds)?;
        self.windows.title_of(candidate)
    }
}

fn scans_out((surface, origin): &PlacedSurface, frame: Rectangle, bounds: ScreenBounds) -> bool {
    *origin == bounds.origin
        && (frame.x, frame.y) == bounds.origin
        && get_children(surface).is_empty()
        && holds_dmabuf(surface)
        && with_renderer_surface_state(surface, |state| fills_screen(state, bounds))
            .unwrap_or(false)
}

fn fills_screen(state: &RendererSurfaceState, bounds: ScreenBounds) -> bool {
    let (Some(buffer), Some(surface), Some(view)) =
        (state.buffer_size(), state.surface_size(), state.view())
    else {
        return false;
    };
    let pixels = |size: Size<i32, Logical>, scale: f64| {
        size.to_f64().to_physical(scale).to_i32_round::<i32>()
    };
    pixels(buffer, f64::from(state.buffer_scale())) == bounds.size
        && pixels(surface, bounds.scale) == bounds.size
        && view.src == SmithayRectangle::from_size(buffer.to_f64())
        && is_opaque(state, surface)
}

fn is_opaque(state: &RendererSurfaceState, surface: Size<i32, Logical>) -> bool {
    let area = |size: Size<i32, Logical>| i64::from(size.w) * i64::from(size.h);
    state.opaque_regions().is_some_and(|regions| {
        regions.iter().map(|region| area(region.size)).sum::<i64>() >= area(surface)
    })
}

fn holds_dmabuf(surface: &WlSurface) -> bool {
    with_renderer_surface_state(surface, |state| {
        state
            .buffer()
            .is_some_and(|buffer| matches!(buffer_type(buffer), Some(BufferType::Dma)))
    })
    .unwrap_or(false)
}

fn overlaps(first: Rectangle, second: Rectangle) -> bool {
    physical_area(first, 1.0).overlaps(physical_area(second, 1.0))
}
