use std::sync::Mutex;

use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::surface::render_elements_from_surface_tree;
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer};
use smithay::input::pointer::{CursorImageAttributes, CursorImageStatus};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{IsAlive, Logical, Point};
use smithay::wayland::compositor::with_states;

use crate::cursor_images::CursorImages;
use crate::scene_element::SceneElement;

pub(crate) struct PointerCursor {
    images: CursorImages,
    status: CursorImageStatus,
}

impl PointerCursor {
    pub(crate) fn load() -> Self {
        Self {
            images: CursorImages::load(),
            status: CursorImageStatus::default_named(),
        }
    }

    pub(crate) fn show(&mut self, status: CursorImageStatus) {
        self.status = status;
    }

    pub(crate) fn status(&self) -> &CursorImageStatus {
        &self.status
    }

    fn drawn_status(&self) -> CursorImageStatus {
        match &self.status {
            CursorImageStatus::Surface(surface) if !surface.alive() => {
                CursorImageStatus::default_named()
            }
            other => other.clone(),
        }
    }

    pub(crate) fn surface(&self) -> Option<&WlSurface> {
        match &self.status {
            CursorImageStatus::Surface(surface) if surface.alive() => Some(surface),
            _ => None,
        }
    }

    pub(crate) fn elements<Backend>(
        &self,
        renderer: &mut Backend,
        (location, scale): (Point<f64, Logical>, f64),
    ) -> Vec<SceneElement<Backend>>
    where
        Backend: Renderer + ImportAll + ImportMem,
        Backend::TextureId: Send + Clone + 'static,
    {
        match self.drawn_status() {
            CursorImageStatus::Hidden => Vec::new(),
            CursorImageStatus::Named(icon) => self
                .images
                .sprite(icon, scale)
                .and_then(|sprite| sprite.element(renderer, (location, scale)))
                .map(SceneElement::from)
                .into_iter()
                .collect(),
            CursorImageStatus::Surface(surface) => {
                surface_elements(renderer, &surface, (location, scale))
            }
        }
    }
}

fn surface_elements<Backend>(
    renderer: &mut Backend,
    surface: &WlSurface,
    (location, scale): (Point<f64, Logical>, f64),
) -> Vec<SceneElement<Backend>>
where
    Backend: Renderer + ImportAll + ImportMem,
    Backend::TextureId: Send + Clone + 'static,
{
    if !surface.alive() {
        return Vec::new();
    }
    let hotspot = with_states(surface, |states| {
        states
            .data_map
            .get::<Mutex<CursorImageAttributes>>()
            .and_then(|attributes| attributes.lock().ok())
            .map(|attributes| attributes.hotspot)
    })
    .unwrap_or_default();
    let origin = (location - hotspot.to_f64())
        .to_physical(scale)
        .to_i32_round();
    render_elements_from_surface_tree(renderer, surface, origin, scale, 1.0, Kind::Unspecified)
}
