use std::mem::take;

use bon::Builder;
use openlde_window_management::{OutputIdentifier, OutputRecord};
use smithay::backend::allocator::Fourcc;
use smithay::backend::drm::DrmDeviceFd;
use smithay::backend::drm::compositor::{DrmCompositor, FrameFlags, RenderFrameResult};
use smithay::backend::renderer::Color32F;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::element::utils::{Relocate, RelocateRenderElement};
use smithay::output::OutputModeSource;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use smithay::utils::{Point, Scale, Transform};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::LitConnector;
use crate::drm_graphics::{DrmGraphics, ScanoutAllocator, ScanoutExporter, unavailable};
use crate::render_list::render_list;

const COLOUR_FORMATS: [Fourcc; 2] = [Fourcc::Xrgb8888, Fourcc::Argb8888];

type ScreenCompositor = DrmCompositor<ScanoutAllocator, ScanoutExporter, (), DrmDeviceFd>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Drawn {
    Queued,
    Unchanged,
}

#[derive(Builder)]
pub(crate) struct DrmScreen {
    compositor: ScreenCompositor,
    identifier: OutputIdentifier,
    background: Color32F,
    #[builder(default)]
    flip_pending: bool,
    #[builder(default)]
    redraw_wanted: bool,
    shown_states: Option<RenderElementStates>,
}

impl DrmScreen {
    pub(crate) fn light(
        graphics: &mut DrmGraphics,
        lit: &LitConnector,
        (identifier, background): (OutputIdentifier, Color32F),
    ) -> Result<(Self, OutputRecord), CompositorError> {
        let name = lit.name();
        let (width, height) = lit.mode.size();
        let surface = graphics
            .device_mutable()
            .create_surface(lit.crtc, lit.mode, &[lit.connector.handle()])
            .map_err(unavailable)?;
        let mode_source = OutputModeSource::Static {
            size: (i32::from(width), i32::from(height)).into(),
            scale: Scale::from(1.0),
            transform: Transform::Normal,
        };
        let compositor = DrmCompositor::new(
            mode_source,
            surface,
            None,
            graphics.scanout_allocator(),
            graphics.scanout_exporter(),
            COLOUR_FORMATS,
            graphics.render_formats()?,
            graphics.device().cursor_size(),
            Some(graphics.gbm()),
        )
        .map_err(unavailable)?;
        let record = OutputRecord::builder()
            .identifier(identifier)
            .name(name)
            .pixel_width(u32::from(width))
            .pixel_height(u32::from(height))
            .scale(1.0)
            .build();
        let screen = Self::builder()
            .compositor(compositor)
            .identifier(identifier)
            .background(background)
            .build();
        Ok((screen, record))
    }

    pub(crate) fn crtc(&self) -> CrtcHandle {
        self.compositor.crtc()
    }

    pub(crate) fn request_redraw(
        &mut self,
        graphics: &mut DrmGraphics,
        state: &HeadlessState,
    ) -> Result<Option<Drawn>, CompositorError> {
        if self.flip_pending {
            self.redraw_wanted = true;
            return Ok(None);
        }
        self.draw(graphics, state).map(Some)
    }

    pub(crate) fn frame_shown(
        &mut self,
        state: &mut HeadlessState,
    ) -> Result<bool, CompositorError> {
        if self.flip_pending {
            self.compositor.frame_submitted().map_err(unavailable)?;
            self.flip_pending = false;
        }
        self.frame_due(state);
        Ok(take(&mut self.redraw_wanted))
    }

    pub(crate) fn frame_due(&mut self, state: &mut HeadlessState) {
        if self.flip_pending {
            return;
        }
        if let Some(states) = self.shown_states.take() {
            state.send_frame_feedback(&states);
        }
    }

    pub(crate) fn reset(&mut self) -> Result<(), CompositorError> {
        self.flip_pending = false;
        self.redraw_wanted = false;
        self.compositor.reset_state().map_err(unavailable)
    }

    fn draw(
        &mut self,
        graphics: &mut DrmGraphics,
        state: &HeadlessState,
    ) -> Result<Drawn, CompositorError> {
        let origin = state
            .outputs
            .logical_origin(self.identifier)
            .unwrap_or_default();
        let offset = Point::from((-origin.0, -origin.1));
        let mut renderer = graphics.renderer()?;
        let elements: Vec<_> = render_list(&mut renderer, &state.scene(), 1.0)
            .into_iter()
            .map(|element| RelocateRenderElement::from_element(element, offset, Relocate::Relative))
            .collect();
        let RenderFrameResult {
            is_empty, states, ..
        } = self
            .compositor
            .render_frame(
                &mut renderer,
                &elements,
                self.background,
                FrameFlags::DEFAULT,
            )
            .map_err(unavailable)?;
        self.shown_states = Some(states);
        if is_empty {
            return Ok(Drawn::Unchanged);
        }
        self.compositor.queue_frame(()).map_err(unavailable)?;
        self.flip_pending = true;
        Ok(Drawn::Queued)
    }
}
