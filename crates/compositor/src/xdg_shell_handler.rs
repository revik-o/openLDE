use smithay::backend::renderer::utils::with_renderer_surface_state;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::Serial;
use smithay::wayland::compositor::{add_post_commit_hook, with_states};
use smithay::wayland::shell::xdg::{
    PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    XdgToplevelSurfaceData,
};

use crate::ToplevelSnapshot;
use crate::compositor_state::HeadlessState;

struct InitialConfigureHook;

impl XdgShellHandler for HeadlessState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let unhooked = with_states(surface.wl_surface(), |states| {
            states
                .data_map
                .insert_if_missing_threadsafe(|| InitialConfigureHook)
        });
        if unhooked {
            add_post_commit_hook::<Self, _>(surface.wl_surface(), |state, _, committed| {
                state.send_initial_configure(committed);
            });
        }
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        answer_after_initial_configure(&surface);
    }

    fn fullscreen_request(&mut self, surface: ToplevelSurface, _output: Option<WlOutput>) {
        answer_after_initial_configure(&surface);
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}

    fn grab(&mut self, _surface: PopupSurface, _seat: WlSeat, _serial: Serial) {}

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }
}

impl HeadlessState {
    pub(crate) fn toplevel_snapshots(&self) -> Vec<ToplevelSnapshot> {
        self.shell
            .toplevel_surfaces()
            .iter()
            .map(describe)
            .collect()
    }

    fn send_initial_configure(&self, committed: &WlSurface) {
        self.shell
            .toplevel_surfaces()
            .iter()
            .filter(|toplevel| toplevel.wl_surface() == committed)
            .filter(|toplevel| !toplevel.is_initial_configure_sent())
            .for_each(|toplevel| {
                toplevel.send_configure();
            });
    }
}

fn answer_after_initial_configure(toplevel: &ToplevelSurface) {
    if toplevel.is_initial_configure_sent() {
        toplevel.send_configure();
    }
}

fn describe(toplevel: &ToplevelSurface) -> ToplevelSnapshot {
    let surface = toplevel.wl_surface();
    let (title, application_identifier) = names(surface);
    let size = with_renderer_surface_state(surface, |state| state.buffer_size()).flatten();
    ToplevelSnapshot::builder()
        .title(title)
        .application_identifier(application_identifier)
        .is_mapped(size.is_some())
        .size(size.map_or((0, 0), |size| (size.w, size.h)))
        .build()
}

fn names(surface: &WlSurface) -> (String, String) {
    with_states(surface, |states| {
        states
            .data_map
            .get::<XdgToplevelSurfaceData>()
            .and_then(|data| data.lock().ok())
            .map(|attributes| {
                (
                    attributes.title.clone().unwrap_or_default(),
                    attributes.app_id.clone().unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    })
}
