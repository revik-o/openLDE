use smithay::reexports::wayland_server::ListeningSocket;

use crate::CompositorError;
use crate::backend_loop::{BackendInputs, BackendLoop};
use crate::drm_display::DrmDisplay;
use crate::drm_graphics::DrmGraphics;

pub(crate) type DrmBackend = BackendLoop<DrmDisplay>;

impl DrmBackend {
    pub(crate) fn start(
        socket: ListeningSocket,
        inputs: BackendInputs<'_>,
    ) -> Result<Self, CompositorError> {
        let background = inputs.0.background();
        Self::serve(socket, inputs, |event_loop, state, sender| {
            let loop_handle = event_loop.handle();
            let mut graphics = DrmGraphics::open(&loop_handle, &sender)?;
            graphics.advertise_dmabuf(state)?;
            graphics.advertise_syncobj(state, loop_handle.clone());
            let mut display =
                DrmDisplay::light(graphics, state, ((loop_handle, sender), background))?;
            display.redraw_all(state)?;
            Ok(display)
        })
    }
}
