use std::marker::PhantomData;
use std::sync::Mutex;

use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::solid::{SolidColorBuffer, SolidColorRenderElement};
use smithay::backend::renderer::element::surface::{
    WaylandSurfaceRenderElement, render_elements_from_surface_tree,
};
use smithay::backend::renderer::element::utils::{
    CropRenderElement, Relocate, RelocateRenderElement,
};
use smithay::backend::renderer::{Color32F, ImportAll, ImportMem, Renderer};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Physical, Point};
use smithay::wayland::compositor::with_states;

use crate::corner_mask::{CornerMask, Outline};
use crate::popup_placement::PlacedSurface;
use crate::scene::Scene;
use crate::scene_element::SceneElement;
use crate::shadow_quads::shadow_elements;
use crate::window_layer::WindowLayer;
use crate::window_registry::WindowRegistry;

#[derive(Default)]
struct SquareBar;

#[derive(Default)]
struct FullscreenFill;

#[derive(Default)]
struct Backing<Purpose> {
    buffer: Mutex<SolidColorBuffer>,
    purpose: PhantomData<Purpose>,
}

pub(crate) fn render_list<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    scale: f64,
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let mut elements = scene
        .pointer
        .map(|location| scene.cursor.elements(renderer, (location, scale)))
        .unwrap_or_default();
    elements.extend(window_elements(renderer, scene, scale));
    elements
}

pub(crate) fn screen_list<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    (origin, scale): ((i32, i32), f64),
) -> Vec<RelocateRenderElement<SceneElement<Backend>>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let offset = offset_of(origin, scale);
    render_list(renderer, scene, scale)
        .into_iter()
        .map(|element| RelocateRenderElement::from_element(element, offset, Relocate::Relative))
        .collect()
}

fn offset_of((x, y): (i32, i32), scale: f64) -> Point<i32, Physical> {
    Point::<i32, Logical>::from((-x, -y))
        .to_f64()
        .to_physical(scale)
        .to_i32_round()
}

fn window_elements<Backend>(
    renderer: &mut Backend,
    scene: &Scene,
    scale: f64,
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    scene
        .windows
        .layers_top_to_bottom()
        .flat_map(|layer| match layer {
            WindowLayer::Surface(placed, None) => surface_elements(renderer, &placed, (scale, 1.0))
                .into_iter()
                .map(SceneElement::from)
                .collect(),
            WindowLayer::Surface(placed, Some(content)) => {
                clipped_elements(renderer, &placed, (content, scale))
            }
            WindowLayer::TitleBar(identifier, (bar, rounded)) => scene
                .title_bars
                .element(renderer, (identifier, bar, scale))
                .into_iter()
                .chain(
                    (!rounded)
                        .then(|| bar_backdrop(scene.windows, (identifier, bar), scale))
                        .flatten()
                        .map(SceneElement::from),
                )
                .collect(),
            WindowLayer::Backdrop(identifier, frame) => {
                fullscreen_backdrop(scene.windows, (identifier, frame), scale)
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
        })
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
    solid_backing::<SquareBar>(surface, (bar, colour), scale)
}

fn fullscreen_backdrop(
    windows: &WindowRegistry,
    (identifier, frame): (WindowIdentifier, Rectangle),
    scale: f64,
) -> Option<SolidColorRenderElement> {
    let surface = windows.toplevel(identifier)?.wl_surface();
    solid_backing::<FullscreenFill>(surface, (frame, Color32F::new(0.0, 0.0, 0.0, 1.0)), scale)
}

fn solid_backing<Purpose: Default + Send + Sync + 'static>(
    surface: &WlSurface,
    (area, colour): (Rectangle, Color32F),
    scale: f64,
) -> Option<SolidColorRenderElement> {
    let location = Point::<i32, Logical>::from((area.x, area.y))
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>();
    with_states(surface, |states| {
        let backing = states
            .data_map
            .get_or_insert_threadsafe(Backing::<Purpose>::default);
        let mut buffer = backing.buffer.lock().ok()?;
        buffer.update((area.width, area.height), colour);
        let element =
            SolidColorRenderElement::from_buffer(&buffer, location, scale, 1.0, Kind::Unspecified);
        Some(element)
    })
}

fn surface_elements<Backend>(
    renderer: &mut Backend,
    (surface, origin): &PlacedSurface,
    (scale, alpha): (f64, f32),
) -> Vec<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    let location = Point::<i32, Logical>::from(*origin)
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>();
    render_elements_from_surface_tree(renderer, surface, location, scale, alpha, Kind::Unspecified)
}
