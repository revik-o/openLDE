use std::iter::once;

use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Rectangle as SmithayRectangle;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::SurfaceCachedState;

use crate::corner_mask::Outline;
use crate::fullscreen_render::surface_size;
use crate::popup_placement::{PlacedSurface, popup_placements};
use crate::shadow_extent::shadow_extent;
use crate::window_registry::WindowRegistry;

pub(crate) enum WindowLayer {
    Surface(PlacedSurface, Option<Outline>),
    Fullscreen(PlacedSurface, Rectangle),
    TitleBar(WindowIdentifier, Outline),
    Backdrop(WindowIdentifier, Rectangle),
    Shadow {
        frame: Rectangle,
        focused: bool,
        rounded: bool,
    },
}

impl WindowLayer {
    pub(crate) fn window(
        (surface, origin): PlacedSurface,
        (content, fullscreen): (Option<Outline>, Option<Rectangle>),
    ) -> impl Iterator<Item = Self> {
        let layer = move |placed, content| match fullscreen {
            Some(frame) => Self::Fullscreen(placed, frame),
            None => Self::Surface(placed, content),
        };
        popup_placements(&surface, origin)
            .into_iter()
            .map(move |popup| layer(popup, None))
            .chain(once(layer((surface, origin), content)))
    }

    pub(crate) fn area(&self) -> Option<Rectangle> {
        match self {
            Self::Surface((surface, origin), _) => {
                let (width, height) = surface_size(surface)?;
                Some(Rectangle {
                    x: origin.0,
                    y: origin.1,
                    width,
                    height,
                })
            }
            Self::TitleBar(_, (bar, _)) => Some(*bar),
            Self::Fullscreen(_, frame) | Self::Backdrop(_, frame) => Some(*frame),
            Self::Shadow { frame, focused, .. } => Some(shadow_extent(*frame, *focused)),
        }
    }

    pub(crate) fn fullscreen(self) -> Option<(PlacedSurface, Rectangle)> {
        match self {
            Self::Fullscreen(placed, frame) => Some((placed, frame)),
            Self::Surface(..) | Self::TitleBar(..) | Self::Backdrop(..) | Self::Shadow { .. } => {
                None
            }
        }
    }

    pub(crate) fn surface(self) -> Option<PlacedSurface> {
        match self {
            Self::Surface(placed, _) | Self::Fullscreen(placed, _) => Some(placed),
            Self::TitleBar(..) | Self::Backdrop(..) | Self::Shadow { .. } => None,
        }
    }
}

impl WindowRegistry {
    pub(crate) fn layers_top_to_bottom(&self) -> impl Iterator<Item = WindowLayer> {
        self.stacking().into_iter().rev().flat_map(|identifier| {
            let covering = self.is_covering(identifier);
            let title_bar = self
                .title_bar(identifier)
                .map(|bar| WindowLayer::TitleBar(identifier, (bar, !covering)));
            let fullscreen = self.is_fullscreen(identifier);
            let content = title_bar
                .is_some()
                .then(|| self.geometry(identifier))
                .flatten()
                .map(|content| (content, !covering));
            let fullscreen_frame = self.frame(identifier).filter(|_| fullscreen);
            let backdrop = fullscreen_frame.map(|frame| WindowLayer::Backdrop(identifier, frame));
            let shadow = self.shadow(identifier).filter(|_| !covering);
            self.placed_window(identifier)
                .into_iter()
                .flat_map(move |placed| WindowLayer::window(placed, (content, fullscreen_frame)))
                .chain(title_bar)
                .chain(backdrop)
                .chain(shadow)
        })
    }

    fn shadow(&self, identifier: WindowIdentifier) -> Option<WindowLayer> {
        let frame = self.frame(identifier)?;
        let rounded = self.title_bar(identifier).is_some();
        let casts = rounded || fills_its_surface(self.toplevel(identifier)?.wl_surface());
        casts.then(|| WindowLayer::Shadow {
            frame,
            focused: self.focused() == Some(identifier),
            rounded,
        })
    }
}

fn fills_its_surface(surface: &WlSurface) -> bool {
    let size = with_renderer_surface_state(surface, |state| state.surface_size()).flatten();
    let geometry = with_states(surface, |states| {
        states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry
    });
    geometry
        .zip(size)
        .is_none_or(|(geometry, size)| geometry.contains_rect(SmithayRectangle::from_size(size)))
}
