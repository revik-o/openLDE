use openlde_window_management::Rectangle;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::solid::SolidColorRenderElement;
use smithay::backend::renderer::element::utils::{CropRenderElement, RescaleRenderElement};
use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::backend::renderer::{Color32F, ImportAll, ImportMem, Renderer};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Scale;

use crate::popup_placement::PlacedSurface;
use crate::render_list::{kinded_elements, solid_backing, surface_elements};
use crate::scene_element::SceneElement;
use crate::screen_bounds::ScreenBounds;
use crate::window_registry::WindowRegistry;
use openlde_window_management::WindowIdentifier;

#[derive(Default)]
struct FullscreenFill;

pub(crate) fn fullscreen_elements<Backend>(
    renderer: &mut Backend,
    placed: &PlacedSurface,
    (frame, bounds): (Rectangle, ScreenBounds),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let area = bounds.covering(frame);
    let stretch = if fills(placed, frame) {
        bounds.stretch(frame)
    } else {
        Scale::from(1.0)
    };
    surface_elements(renderer, placed, (bounds.scale, 1.0))
        .into_iter()
        .map(|element| RescaleRenderElement::from_element(element, area.loc, stretch))
        .filter_map(|element| CropRenderElement::from_element(element, bounds.scale, area))
        .map(SceneElement::from)
        .collect()
}

pub(crate) fn direct_elements<Backend>(
    renderer: &mut Backend,
    placed: &PlacedSurface,
    scale: f64,
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    kinded_elements(renderer, placed, (scale, 1.0, Kind::ScanoutCandidate))
        .into_iter()
        .map(SceneElement::from)
        .collect()
}

pub(crate) fn fullscreen_backdrop(
    windows: &WindowRegistry,
    (identifier, frame): (WindowIdentifier, Rectangle),
    bounds: ScreenBounds,
) -> Option<SolidColorRenderElement> {
    let surface = windows.toplevel(identifier)?.wl_surface();
    let black = Color32F::new(0.0, 0.0, 0.0, 1.0);
    solid_backing::<FullscreenFill>(surface, (bounds.covering(frame), black))
}

fn fills((surface, origin): &PlacedSurface, frame: Rectangle) -> bool {
    *origin == (frame.x, frame.y) && surface_size(surface) == Some((frame.width, frame.height))
}

pub(crate) fn surface_size(surface: &WlSurface) -> Option<(i32, i32)> {
    with_renderer_surface_state(surface, |state| state.surface_size())
        .flatten()
        .map(|size| (size.w, size.h))
}
