use std::mem::{replace, take};
use std::sync::Mutex;

use bon::Builder;
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer};
use smithay::input::pointer::{CursorIcon, CursorImageAttributes, CursorImageStatus};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{IsAlive, Logical, Physical, Point};
use smithay::wayland::compositor::with_states;

use crate::cursor_enlargement::CursorEnlargement;
use crate::cursor_images::CursorImages;
use crate::render_list::tree_elements;
use crate::scene_element::SceneElement;

#[derive(Builder)]
pub(crate) struct PointerCursor {
    images: CursorImages,
    status: CursorImageStatus,
    #[builder(default)]
    surfaces_given_outputs: Vec<WlSurface>,
    #[builder(default)]
    shows_resize: bool,
    #[builder(default)]
    pub(crate) enlargement: CursorEnlargement,
}

impl PointerCursor {
    pub(crate) fn load() -> Self {
        Self::builder()
            .images(CursorImages::load())
            .status(CursorImageStatus::default_named())
            .build()
    }

    pub(crate) fn replace_surfaces_given_outputs(
        &mut self,
        surfaces: Vec<WlSurface>,
    ) -> Vec<WlSurface> {
        replace(&mut self.surfaces_given_outputs, surfaces)
    }

    pub(crate) fn show(&mut self, status: CursorImageStatus) {
        self.status = status;
        self.shows_resize = false;
    }

    pub(crate) fn show_resize(&mut self, icon: Option<CursorIcon>) {
        if let Some(icon) = icon {
            self.status = CursorImageStatus::Named(icon);
            self.shows_resize = true;
        } else if take(&mut self.shows_resize) {
            self.status = CursorImageStatus::default_named();
        }
    }

    #[cfg(test)]
    pub(crate) fn status(&self) -> &CursorImageStatus {
        &self.status
    }

    pub(crate) fn drawn_status(&self) -> CursorImageStatus {
        match &self.status {
            CursorImageStatus::Surface(surface) if !surface.alive() => {
                CursorImageStatus::default_named()
            }
            other => other.clone(),
        }
    }

    pub(crate) fn surface(&self) -> Option<WlSurface> {
        match self.drawn_status() {
            CursorImageStatus::Surface(surface) => Some(surface),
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
        let enlarged = self.images.enlarged_arrow((self.enlargement.size(), scale));
        if let Some((sprite, edge)) = enlarged {
            return sprite
                .scaled_element(renderer, (location, scale, edge))
                .map(SceneElement::from)
                .into_iter()
                .collect();
        }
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
    let origin = cursor_pixel_origin(surface, location, scale);
    tree_elements(
        renderer,
        surface,
        (origin.to_f64(), scale, 1.0, Kind::Unspecified),
    )
    .into_iter()
    .map(SceneElement::from)
    .collect()
}

pub(crate) fn cursor_pixel_origin(
    surface: &WlSurface,
    pointer_location: Point<f64, Logical>,
    scale: f64,
) -> Point<i32, Physical> {
    cursor_origin(surface, pointer_location)
        .to_physical(scale)
        .to_i32_round()
}

pub(crate) fn cursor_origin(
    surface: &WlSurface,
    pointer_location: Point<f64, Logical>,
) -> Point<f64, Logical> {
    let hotspot = with_states(surface, |states| {
        states
            .data_map
            .get::<Mutex<CursorImageAttributes>>()
            .and_then(|attributes| attributes.lock().ok())
            .map(|attributes| attributes.hotspot)
    })
    .unwrap_or_default();
    pointer_location - hotspot.to_f64()
}
