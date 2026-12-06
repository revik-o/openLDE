use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::surface::{
    WaylandSurfaceRenderElement, render_elements_from_surface_tree,
};
use smithay::backend::renderer::{ImportAll, Renderer};
use smithay::utils::{Logical, Point};

use crate::window_registry::WindowRegistry;

pub(crate) fn render_list<Backend>(
    renderer: &mut Backend,
    windows: &WindowRegistry,
    scale: f64,
) -> Vec<WaylandSurfaceRenderElement<Backend>>
where
    Backend: Renderer + ImportAll,
    Backend::TextureId: Clone + 'static,
{
    windows
        .placed_top_to_bottom()
        .flat_map(|(surface, origin)| {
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
        })
        .collect()
}
