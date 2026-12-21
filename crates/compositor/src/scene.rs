use bon::Builder;
use smithay::utils::{Logical, Point};

use crate::compositor_state::HeadlessState;
use crate::offscreen_output::OffscreenOutput;
use crate::pointer_cursor::PointerCursor;
use crate::pointer_visibility::PointerVisibility;
use crate::shadow_textures::ShadowTextures;
use crate::title_bars::TitleBars;
use crate::window_registry::WindowRegistry;

#[derive(Builder)]
pub(crate) struct Scene<'state> {
    pub(crate) windows: &'state WindowRegistry,
    pub(crate) title_bars: &'state TitleBars,
    pub(crate) shadows: &'state ShadowTextures,
    pub(crate) cursor: &'state PointerCursor,
    pub(crate) pointer: Option<Point<f64, Logical>>,
}

impl<'state> Scene<'state> {
    pub(crate) fn assemble(
        (windows, title_bars, shadows): (
            &'state WindowRegistry,
            &'state TitleBars,
            &'state ShadowTextures,
        ),
        cursor: &'state PointerCursor,
        pointer: Option<Point<f64, Logical>>,
    ) -> Self {
        Self::builder()
            .windows(windows)
            .title_bars(title_bars)
            .shadows(shadows)
            .cursor(cursor)
            .maybe_pointer(pointer)
            .build()
    }
}

impl HeadlessState {
    pub(crate) fn scene(&self) -> Scene<'_> {
        Scene::assemble(
            (&self.windows, &self.title_bars, &self.shadows),
            &self.cursor,
            self.pointer_location,
        )
    }

    pub(crate) fn with_scene<Rendered>(
        &mut self,
        pointer: PointerVisibility,
        render: impl FnOnce(&mut OffscreenOutput, &Scene) -> Rendered,
    ) -> Rendered {
        let mut scene = Scene::assemble(
            (&self.windows, &self.title_bars, &self.shadows),
            &self.cursor,
            self.pointer_location,
        );
        scene.pointer = scene
            .pointer
            .filter(|_| pointer == PointerVisibility::Shown);
        render(&mut self.offscreen, &scene)
    }
}
