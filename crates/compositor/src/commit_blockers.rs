use std::io::Result as IoResult;

use smithay::reexports::calloop::EventSource;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::wayland::compositor::{Blocker, CompositorHandler, add_blocker};

use crate::compositor_state::HeadlessState;

pub(crate) fn hold_commit<Held, Source>(
    state: &mut HeadlessState,
    surface: &WlSurface,
    (blocker, source): (Held, Source),
) where
    Held: Blocker + Send + 'static,
    Source: EventSource<Event = (), Ret = IoResult<()>> + 'static,
{
    let Some(loop_handle) = state.syncobj.loop_handle() else {
        return;
    };
    let Some(client) = surface.client() else {
        return;
    };
    let key = state.syncobj.sources.reserve_key();
    let client_identifier = client.id();
    let inserted = loop_handle.insert_source(source, move |(), _, state| {
        state.syncobj.sources.forget(&client.id(), key);
        let display = state.display.clone();
        state
            .client_compositor_state(&client)
            .blocker_cleared(state, &display);
        Ok(())
    });
    if let Ok(token) = inserted {
        state
            .syncobj
            .sources
            .record((client_identifier, key), token);
        add_blocker(surface, blocker);
    }
}
