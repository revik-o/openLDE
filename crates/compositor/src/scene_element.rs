use smithay::backend::renderer::element::memory::MemoryRenderBufferRenderElement;
use smithay::backend::renderer::element::solid::SolidColorRenderElement;
use smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement;
use smithay::backend::renderer::element::utils::{CropRenderElement, RescaleRenderElement};
use smithay::backend::renderer::{ImportAll, ImportMem};
use smithay::render_elements;

render_elements! {
    pub(crate) SceneElement<Backend> where Backend: ImportAll + ImportMem;
    Surface = WaylandSurfaceRenderElement<Backend>,
    Memory = MemoryRenderBufferRenderElement<Backend>,
    Solid = SolidColorRenderElement,
    Clipped = CropRenderElement<WaylandSurfaceRenderElement<Backend>>,
    Stretched = CropRenderElement<RescaleRenderElement<WaylandSurfaceRenderElement<Backend>>>,
    Shadow = CropRenderElement<RescaleRenderElement<MemoryRenderBufferRenderElement<Backend>>>,
}
