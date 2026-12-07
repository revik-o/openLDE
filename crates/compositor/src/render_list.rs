use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::surface::render_elements_from_surface_tree;
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer};
use smithay::utils::{Logical, Point};

use crate::scene::Scene;
use crate::scene_element::SceneElement;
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
            WindowLayer::Surface(surface, origin) => {
                let location = Point::<i32, Logical>::from(origin)
                    .to_f64()
                    .to_physical(scale)
                    .to_i32_round::<i32>();
                render_elements_from_surface_tree(
                    renderer,
                    &surface,
                    location,
                    scale,
                    1.0,
                    Kind::Unspecified,
                )
            }
            WindowLayer::TitleBar(identifier, bar) => scene
                .title_bars
                .element(renderer, (identifier, bar, scale))
                .into_iter()
                .collect(),
        })
        .collect()
}
