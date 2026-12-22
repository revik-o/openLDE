use std::marker::PhantomData;
use std::sync::Mutex;

use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::solid::{SolidColorBuffer, SolidColorRenderElement};
use smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement;
use smithay::backend::renderer::element::utils::{
    CropRenderElement, Relocate, RelocateRenderElement,
};
use smithay::backend::renderer::utils::RendererSurfaceStateUserData;
use smithay::backend::renderer::{Color32F, ImportAll, ImportMem, Renderer};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Physical, Point, Rectangle as SmithayRectangle, Scale};
use smithay::wayland::compositor::{
    SurfaceData, TraversalAction, with_states, with_surface_tree_downward,
};

use crate::corner_mask::{CornerMask, Outline};
use crate::fullscreen_render::{direct_elements, fullscreen_backdrop, fullscreen_elements};
use crate::physical_area::physical_area;
use crate::popup_placement::PlacedSurface;
use crate::refused_buffers::{is_refused, report_failed_import};
use crate::scanout_candidate::scanout_candidate;
use crate::scene::Scene;
use crate::scene_element::SceneElement;
use crate::screen_bounds::ScreenBounds;
use crate::shadow_quads::shadow_elements;
use crate::window_layer::WindowLayer;
use crate::window_registry::WindowRegistry;

#[derive(Default)]
struct SquareBar;

#[derive(Default)]
struct Backing<Purpose> {
    buffer: Mutex<SolidColorBuffer>,
    purpose: PhantomData<Purpose>,
}

pub(crate) fn render_list<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    bounds: ScreenBounds,
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let mut elements = scene
        .pointer
        .map(|location| scene.cursor.elements(renderer, (location, bounds.scale)))
        .unwrap_or_default();
    elements.extend(window_elements(renderer, scene, bounds));
    elements
}

pub(crate) fn screen_list<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    bounds: ScreenBounds,
) -> Vec<RelocateRenderElement<SceneElement<Backend>>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let offset = bounds.offset();
    render_list(renderer, scene, bounds)
        .into_iter()
        .map(|element| RelocateRenderElement::from_element(element, offset, Relocate::Relative))
        .collect()
}

fn window_elements<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    bounds: ScreenBounds,
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let direct = scanout_candidate(scene.windows, bounds);
    scene
        .windows
        .layers_top_to_bottom()
        .flat_map(|layer| layer_elements(renderer, scene, (layer, bounds, direct)))
        .collect()
}

fn layer_elements<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    (layer, bounds, direct): (WindowLayer, ScreenBounds, Option<WindowIdentifier>),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let scale = bounds.scale;
    match layer {
        WindowLayer::Surface(placed, None) => surface_elements(renderer, &placed, (scale, 1.0))
            .into_iter()
            .map(SceneElement::from)
            .collect(),
        WindowLayer::Surface(placed, Some(content)) => {
            clipped_elements(renderer, &placed, (content, scale))
        }
        WindowLayer::Fullscreen(placed, _)
            if direct.is_some() && scene.windows.identifier_of(&placed.0) == direct =>
        {
            direct_elements(renderer, &placed, scale)
        }
        WindowLayer::Fullscreen(placed, frame) => {
            fullscreen_elements(renderer, &placed, (frame, bounds))
        }
        WindowLayer::TitleBar(identifier, outline) => {
            title_bar_elements(renderer, scene, (identifier, outline, scale))
        }
        WindowLayer::Backdrop(identifier, _) if direct == Some(identifier) => Vec::new(),
        WindowLayer::Backdrop(identifier, frame) => {
            fullscreen_backdrop(scene.windows, (identifier, frame), bounds)
                .map(SceneElement::from)
                .into_iter()
                .collect()
        }
        WindowLayer::Shadow {
            frame,
            focused,
            rounded,
        } => {
            let window = CornerMask::covering((frame, rounded), scale);
            shadow_elements(renderer, scene.shadows, (&window, focused, scale))
        }
    }
}

fn title_bar_elements<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    (identifier, (bar, rounded), scale): (WindowIdentifier, Outline, f64),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    scene
        .title_bars
        .element(renderer, (identifier, bar, scale))
        .into_iter()
        .chain(
            (!rounded)
                .then(|| bar_backdrop(scene.windows, (identifier, bar), scale))
                .flatten()
                .map(SceneElement::from),
        )
        .collect()
}

fn clipped_elements<Backend>(
    renderer: &mut Backend,
    placed: &PlacedSurface,
    (content, scale): (Outline, f64),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    CornerMask::covering(content, scale)
        .pieces()
        .flat_map(|(area, alpha)| {
            surface_elements(renderer, placed, (scale, alpha))
                .into_iter()
                .filter_map(move |element| CropRenderElement::from_element(element, scale, area))
                .map(SceneElement::from)
        })
        .collect()
}

fn bar_backdrop(
    windows: &WindowRegistry,
    (identifier, bar): (WindowIdentifier, Rectangle),
    scale: f64,
) -> Option<SolidColorRenderElement> {
    let surface = windows.toplevel(identifier)?.wl_surface();
    let colour = TitleBarTokens::for_scheme(ColourScheme::DEFAULT).background();
    let colour = Color32F::from(
        [colour.red(), colour.green(), colour.blue(), colour.alpha()]
            .map(|channel| f32::from(channel) / f32::from(u8::MAX)),
    );
    solid_backing::<SquareBar>(surface, (physical_area(bar, scale), colour))
}

pub(crate) fn solid_backing<Purpose: Default + Send + Sync + 'static>(
    surface: &WlSurface,
    (area, colour): (SmithayRectangle<i32, Physical>, Color32F),
) -> Option<SolidColorRenderElement> {
    with_states(surface, |states| {
        let backing = states
            .data_map
            .get_or_insert_threadsafe(Backing::<Purpose>::default);
        let mut buffer = backing.buffer.lock().ok()?;
        buffer.update((area.size.w, area.size.h), colour);
        let element =
            SolidColorRenderElement::from_buffer(&buffer, area.loc, 1.0, 1.0, Kind::Unspecified);
        Some(element)
    })
}

pub(crate) fn surface_elements<Backend>(
    renderer: &mut Backend,
    placed: &PlacedSurface,
    (scale, alpha): (f64, f32),
) -> Vec<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    kinded_elements(renderer, placed, (scale, alpha, Kind::Unspecified))
}

pub(crate) fn kinded_elements<Backend>(
    renderer: &mut Backend,
    (surface, origin): &PlacedSurface,
    (scale, alpha, kind): (f64, f32, Kind),
) -> Vec<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let location = Point::<i32, Logical>::from(*origin)
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>();
    tree_elements(renderer, surface, (location.to_f64(), scale, alpha, kind))
}

pub(crate) fn tree_elements<Backend>(
    renderer: &mut Backend,
    surface: &WlSurface,
    (location, scale, alpha, kind): (Point<f64, Physical>, f64, f32, Kind),
) -> Vec<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let scale = Scale::from(scale);
    let mut elements = Vec::new();
    with_surface_tree_downward(
        surface,
        location,
        |_, states, location| match view_offset(states, scale) {
            Some(offset) => TraversalAction::DoChildren(*location + offset),
            None => TraversalAction::SkipChildren,
        },
        |surface, states, location| {
            let offset = view_offset(states, scale);
            let placed = offset.map(|offset| *location + offset);
            let element = placed.and_then(|placed| {
                imported_element(renderer, (surface, states), (placed, alpha, kind))
            });
            elements.extend(element);
        },
        |_, _, _| true,
    );
    elements
}

fn view_offset(states: &SurfaceData, scale: Scale<f64>) -> Option<Point<f64, Physical>> {
    let data = states.data_map.get::<RendererSurfaceStateUserData>()?;
    let view = data.lock().ok()?.view()?;
    Some(view.offset.to_f64().to_physical(scale))
}

fn imported_element<Backend>(
    renderer: &mut Backend,
    (surface, states): (&WlSurface, &SurfaceData),
    (location, alpha, kind): (Point<f64, Physical>, f32, Kind),
) -> Option<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    if is_refused::<Backend::TextureId>(states) {
        return None;
    }
    WaylandSurfaceRenderElement::from_surface(renderer, surface, states, location, alpha, kind)
        .unwrap_or_else(|failure| {
            report_failed_import::<Backend::TextureId>(states, &failure);
            None
        })
}
