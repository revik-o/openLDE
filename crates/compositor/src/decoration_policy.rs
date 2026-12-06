use std::sync::Mutex;

use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
use smithay::wayland::compositor::with_states;
use smithay::wayland::shell::xdg::ToplevelSurface;

#[derive(Default)]
struct DecorationPolicy(Mutex<Option<Mode>>);

pub(crate) fn record(toplevel: &ToplevelSurface, mode: Option<Mode>) {
    with_states(toplevel.wl_surface(), |states| {
        states
            .data_map
            .insert_if_missing_threadsafe(DecorationPolicy::default);
        states
            .data_map
            .get::<DecorationPolicy>()
            .and_then(|policy| policy.0.lock().ok())
            .into_iter()
            .for_each(|mut recorded| *recorded = mode);
    });
}

pub(crate) fn restore(toplevel: &ToplevelSurface) {
    let recorded = with_states(toplevel.wl_surface(), |states| {
        states
            .data_map
            .get::<DecorationPolicy>()
            .and_then(|policy| policy.0.lock().ok())
            .and_then(|recorded| *recorded)
    });
    if recorded.is_some() {
        toplevel.with_pending_state(|state| state.decoration_mode = recorded);
    }
}
