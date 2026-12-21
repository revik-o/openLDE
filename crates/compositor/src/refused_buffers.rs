use std::any::TypeId;
use std::fmt::Display;
use std::sync::Mutex;

use smithay::backend::renderer::pixman::PixmanTexture;
use smithay::backend::renderer::utils::RendererSurfaceStateUserData;
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::{Resource, Weak};
use smithay::wayland::compositor::SurfaceData;
use tracing::{debug, warn};

#[derive(Default)]
struct RefusedBuffer(Mutex<Option<Weak<WlBuffer>>>);

fn offscreen_draw<Texture: 'static>() -> bool {
    TypeId::of::<Texture>() == TypeId::of::<PixmanTexture>()
}

fn current_buffer(states: &SurfaceData) -> Option<WlBuffer> {
    let data = states.data_map.get::<RendererSurfaceStateUserData>()?;
    let state = data.lock().ok()?;
    state.buffer().map(|buffer| WlBuffer::clone(buffer))
}

pub(crate) fn is_refused<Texture: 'static>(states: &SurfaceData) -> bool {
    if !offscreen_draw::<Texture>() {
        return false;
    }
    let Some(buffer) = current_buffer(states) else {
        return false;
    };
    states
        .data_map
        .get::<RefusedBuffer>()
        .and_then(|refused| refused.0.lock().ok()?.clone())
        .and_then(|refused| refused.upgrade().ok())
        .is_some_and(|refused| refused == buffer)
}

pub(crate) fn report_failed_import<Texture: 'static>(states: &SurfaceData, failure: &impl Display) {
    let buffer = current_buffer(states).filter(|_| offscreen_draw::<Texture>());
    buffer.map_or_else(
        || warn!("Failed to import surface: {failure}"),
        |buffer| remember(states, &buffer),
    );
}

fn remember(states: &SurfaceData, buffer: &WlBuffer) {
    let refused = states
        .data_map
        .get_or_insert_threadsafe(RefusedBuffer::default);
    if let Ok(mut slot) = refused.0.lock() {
        *slot = Some(buffer.downgrade());
    }
    debug!(buffer = ?buffer.id(), "offscreen draw refuses a buffer it cannot import");
}
