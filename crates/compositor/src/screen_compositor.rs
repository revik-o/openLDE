use openlde_window_management::automatic_scale;
use smithay::backend::allocator::Fourcc;
use smithay::backend::drm::DrmDeviceFd;
use smithay::backend::drm::compositor::DrmCompositor;
use smithay::desktop::utils::OutputPresentationFeedback;
use smithay::output::OutputModeSource;
use smithay::reexports::drm::control::Mode as DisplayMode;
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use smithay::utils::{Scale, Transform};

use crate::CompositorError;
use crate::drm_connectors::ConnectedConnector;
use crate::drm_graphics::{DrmGraphics, ScanoutAllocator, ScanoutExporter, unavailable};

const COLOUR_FORMATS: [Fourcc; 2] = [Fourcc::Xrgb8888, Fourcc::Argb8888];

pub(crate) type QueuedFeedback = Option<OutputPresentationFeedback>;

pub(crate) type ScreenCompositor =
    DrmCompositor<ScanoutAllocator, ScanoutExporter, QueuedFeedback, DrmDeviceFd>;

pub(crate) fn scale_of_mode(mode: DisplayMode) -> f64 {
    let (width, height) = mode.size();
    automatic_scale(u32::from(width), u32::from(height))
}

pub(crate) fn screen_compositor(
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
