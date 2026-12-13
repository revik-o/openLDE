use openlde_window_management::Rectangle;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::surface::{
    WaylandSurfaceRenderElement, render_elements_from_surface_tree,
};
use smithay::backend::renderer::element::utils::{
    CropRenderElement, Relocate, RelocateRenderElement,
};
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer};
use smithay::utils::{Logical, Physical, Point};

use crate::corner_mask::CornerMask;
use crate::popup_placement::PlacedSurface;
use crate::scene::Scene;
use crate::scene_element::SceneElement;
use crate::shadow_quads::shadow_elements;
use crate::window_layer::WindowLayer;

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
            WindowLayer::TitleBar(identifier, bar) => scene
                .title_bars
                .element(renderer, (identifier, bar, scale))
                .into_iter()
                .collect(),
            WindowLayer::Shadow {
                frame,
                focused,
                rounded,
            } => {
                let window = if rounded {
                    CornerMask::covering(frame, scale)
                } else {
                    CornerMask::square(frame, scale)
                };
                shadow_elements(renderer, scene.shadows, (&window, focused, scale))
            }
        })
        .collect()
}

fn clipped_elements<Backend>(
    renderer: &mut Backend,
    placed: &PlacedSurface,
    (content, scale): (Rectangle, f64),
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
