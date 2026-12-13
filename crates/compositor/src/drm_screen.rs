use std::mem::take;

use bon::Builder;
use openlde_window_management::{OutputIdentifier, OutputRecord, automatic_scale};
use smithay::backend::allocator::Fourcc;
use smithay::backend::drm::DrmDeviceFd;
use smithay::backend::drm::compositor::{DrmCompositor, FrameFlags, RenderFrameResult};
use smithay::backend::renderer::Color32F;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::element::utils::{Relocate, RelocateRenderElement};
use smithay::output::{Mode as OutputMode, OutputModeSource};
use smithay::reexports::drm::control::Mode as DisplayMode;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use smithay::utils::{Logical, Physical, Point, Scale, Transform};
use tracing::{info, warn};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::drm_connectors::ConnectedConnector;
use crate::drm_graphics::{DrmGraphics, ScanoutAllocator, ScanoutExporter, unavailable};
use crate::render_list::render_list;

const COLOUR_FORMATS: [Fourcc; 2] = [Fourcc::Xrgb8888, Fourcc::Argb8888];
const MODE_ATTEMPTS: usize = 4;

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
    scale: f64,
    #[builder(default)]
    flip_pending: bool,
    #[builder(default)]
    redraw_wanted: bool,
    shown_states: Option<RenderElementStates>,
}

impl DrmScreen {
    pub(crate) fn light(
        graphics: &mut DrmGraphics,
        connected: &ConnectedConnector,
        (crtc, identifier, background): (CrtcHandle, OutputIdentifier, Color32F),
    ) -> Result<(Self, OutputRecord), CompositorError> {
        let name = connected.name();
        let (screen, mode) = connected
            .modes
            .iter()
            .take(MODE_ATTEMPTS)
            .find_map(|mode| {
                screen_compositor(graphics, connected, (crtc, *mode))
                    .and_then(|compositor| {
                        let looks = (identifier, background, scale_of_mode(*mode));
                        Self::first_frame(graphics, compositor, looks)
                    })
                    .inspect_err(|error| {
                        warn!(connector = %name, ?mode, ?error, "DRM mode refused");
                    })
                    .ok()
                    .map(|screen| (screen, *mode))
            })
            .ok_or(CompositorError::Unavailable)?;
        let (width, height) = mode.size();
        let refresh = OutputMode::from(mode).refresh;
        info!(
            "{name}: {width}x{height} at {:.3} Hz, scale {}",
            f64::from(refresh) / 1000.0,
            screen.scale
        );
        let record = OutputRecord::builder()
            .identifier(identifier)
            .name(name)
            .pixel_width(u32::from(width))
            .pixel_height(u32::from(height))
            .refresh_millihertz(u32::try_from(refresh).unwrap_or(60_000))
            .scale(screen.scale)
            .build();
        Ok((screen, record))
    }

    fn first_frame(
        graphics: &mut DrmGraphics,
        compositor: ScreenCompositor,
        (identifier, background, scale): (OutputIdentifier, Color32F, f64),
    ) -> Result<Self, CompositorError> {
        let mut screen = Self::builder()
            .compositor(compositor)
            .identifier(identifier)
            .background(background)
            .scale(scale)
            .build();
        if graphics.is_active() {
            screen.draw(graphics, None)?;
        }
        Ok(screen)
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
        self.draw(graphics, Some(state)).map(Some)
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
        state: Option<&HeadlessState>,
    ) -> Result<Drawn, CompositorError> {
        let mut renderer = graphics.renderer()?;
        let elements: Vec<_> = state
            .into_iter()
            .flat_map(|state| {
                let origin = state
                    .outputs
                    .logical_origin(self.identifier)
                    .unwrap_or_default();
                let offset = offset_of(origin, self.scale);
                render_list(&mut renderer, &state.scene(), self.scale)
                    .into_iter()
                    .map(move |element| {
                        RelocateRenderElement::from_element(element, offset, Relocate::Relative)
                    })
            })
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

fn scale_of_mode(mode: DisplayMode) -> f64 {
    let (width, height) = mode.size();
    automatic_scale(u32::from(width), u32::from(height))
}

fn offset_of((x, y): (i32, i32), scale: f64) -> Point<i32, Physical> {
    Point::<i32, Logical>::from((-x, -y))
        .to_f64()
        .to_physical(scale)
        .to_i32_round()
}

fn screen_compositor(
    graphics: &mut DrmGraphics,
    connected: &ConnectedConnector,
    (crtc, mode): (CrtcHandle, DisplayMode),
) -> Result<ScreenCompositor, CompositorError> {
    let (width, height) = mode.size();
    let surface = graphics
        .device_mutable()
        .create_surface(crtc, mode, &[connected.connector.handle()])
        .map_err(unavailable)?;
    let mode_source = OutputModeSource::Static {
        size: (i32::from(width), i32::from(height)).into(),
        scale: Scale::from(scale_of_mode(mode)),
        transform: Transform::Normal,
    };
    DrmCompositor::new(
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
    .map_err(unavailable)
}
