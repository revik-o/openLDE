use std::mem::take;

use openlde_window_management::{OutputLayout, Size};
use smithay::backend::renderer::utils::{on_commit_buffer_handler, with_renderer_surface_state};
use smithay::desktop::PopupKind;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::reexports::wayland_server::protocol::wl_seat::WlSeat;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::ResizeEdge;
use smithay::utils::{IsAlive, Serial};
use smithay::wayland::compositor::{
    BufferAssignment, SurfaceAttributes, add_post_commit_hook, with_states,
};
use smithay::wayland::shell::xdg::{
    Configure, PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    XdgToplevelSurfaceData,
};

use crate::compositor_state::HeadlessState;
use crate::decoration_policy::restore;
use crate::fullscreen::forget_early_request;
use crate::{CompositorError, DecorationMode, ToplevelSnapshot};

pub(crate) const LARGEST_SIDE: i32 = 16_384;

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
                state.await_initial_configure(committed);
            });
        }
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        discard_buffer(surface.wl_surface());
        forget_early_request(surface.wl_surface());
        self.unmap(surface.wl_surface());
    }

    fn title_changed(&mut self, surface: ToplevelSurface) {
        self.windows.rename(surface.wl_surface());
    }

    fn app_id_changed(&mut self, surface: ToplevelSurface) {
        self.windows.rename(surface.wl_surface());
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        self.follow_maximize_request(&surface, true);
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        self.follow_maximize_request(&surface, false);
    }

    fn fullscreen_request(&mut self, surface: ToplevelSurface, output: Option<WlOutput>) {
        self.fullscreen_on_request(&surface, output.as_ref());
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        self.unfullscreen_on_request(&surface);
    }

    fn move_request(&mut self, surface: ToplevelSurface, _seat: WlSeat, serial: Serial) {
        if !self.holds_covering(&surface) {
            self.move_on_request(&surface, serial);
        }
    }

    fn resize_request(
        &mut self,
        surface: ToplevelSurface,
        _seat: WlSeat,
        serial: Serial,
        edges: ResizeEdge,
    ) {
        self.resize_on_request(&surface, (serial, edges));
    }

    fn ack_configure(&mut self, surface: WlSurface, configure: Configure) {
        if let Configure::Toplevel(configure) = configure {
            self.windows.acknowledge_resize(&surface, configure.serial);
        }
    }

    fn new_popup(&mut self, surface: PopupSurface, positioner: PositionerState) {
        self.constrain_popup(&surface, positioner);
        let _ = self.popups.track_popup(PopupKind::Xdg(surface));
    }

    fn grab(&mut self, surface: PopupSurface, seat: WlSeat, serial: Serial) {
        self.grab_popup((surface, &seat), serial);
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        self.constrain_popup(&surface, positioner);
        surface.send_repositioned(token);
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

    pub(crate) fn resize_toplevel(
        &mut self,
        title: &str,
        size: (i32, i32),
    ) -> Result<(), CompositorError> {
        let toplevel = self
            .shell
            .toplevel_surfaces()
            .iter()
            .find(|toplevel| names(toplevel.wl_surface()).0 == title)
            .ok_or(CompositorError::Unavailable)?;
        toplevel.with_pending_state(|pending| pending.size = Some(size.into()));
        toplevel.send_configure();
        self.display
            .flush_clients()
            .map_err(|_| CompositorError::Unavailable)
    }

    pub(crate) fn note_toplevel_commit(&mut self, surface: &WlSurface) {
        if self.windows.identifier_of(surface).is_none() && self.is_live_toplevel(surface) {
            self.open_timings.note_commit(surface);
        }
    }

    fn is_live_toplevel(&self, surface: &WlSurface) -> bool {
        self.shell
            .toplevel_surfaces()
            .iter()
            .any(|toplevel| toplevel.wl_surface() == surface)
    }

    pub(crate) fn follow_mapping(&mut self, committed: &WlSurface) {
        let listed = self.windows.identifier_of(committed).is_some();
        match (committed_size(committed), listed) {
            (Some(_), false) => self.enter_window_list(committed),
            (None, true) => self.unmap(committed),
            (Some(size), true) => self.follow_commit(committed, size),
            (None, false) => {}
        }
    }

    fn follow_commit(&mut self, committed: &WlSurface, size: Size) {
        let bounds = self.outputs.bounds();
        if self.windows.follow_commit(committed, (size, bounds)) {
            self.refresh_title_bars(None);
            self.refresh_pointer_focus();
        }
    }

    fn unmap(&mut self, surface: &WlSurface) {
        self.due_initial_configures.retain(|due| due != surface);
        self.leave_window_list(surface);
    }

    pub(crate) fn leave_window_list(&mut self, surface: &WlSurface) {
        self.open_timings.forget(surface);
        if self.windows.remove(surface) {
            self.leave_outputs(surface);
            self.synchronize_keyboard_focus();
        }
    }

    pub(crate) fn place_waiting_windows(&mut self) {
        let Some(usable_area) = self.outputs.primary_area(OutputLayout::usable_area) else {
            return;
        };
        self.windows.place_waiting(usable_area, committed_size);
        self.refresh_title_bars(None);
    }

    fn enter_window_list(&mut self, committed: &WlSurface) {
        let Some(toplevel) = self
            .shell
            .toplevel_surfaces()
            .iter()
            .find(|toplevel| toplevel.wl_surface() == committed)
        else {
            return;
        };
        self.windows.add(toplevel.clone());
        self.open_timings.mark_mapped(committed);
        self.place_waiting_windows();
        self.windows.focus_surface(committed);
        self.cover_as_asked_early(committed);
        self.synchronize_keyboard_focus();
    }

    fn await_initial_configure(&mut self, committed: &WlSurface) {
        if !self.due_initial_configures.contains(committed) {
            self.due_initial_configures.push(committed.clone());
        }
    }

    pub(crate) fn send_due_initial_configures(&mut self) {
        take(&mut self.due_initial_configures)
            .iter()
            .for_each(|committed| self.send_initial_configure(committed));
    }

    fn send_initial_configure(&self, committed: &WlSurface) {
        self.shell
            .toplevel_surfaces()
            .iter()
            .filter(|toplevel| toplevel.wl_surface() == committed)
            .filter(|toplevel| !toplevel.is_initial_configure_sent())
            .for_each(|toplevel| {
                restore(toplevel);
                self.refresh_early_fullscreen(toplevel);
                toplevel.send_configure();
            });
    }
}

fn discard_buffer(surface: &WlSurface) {
    if !surface.alive() {
        return;
    }
    with_states(surface, |states| {
        states
            .cached_state
            .get::<SurfaceAttributes>()
            .current()
            .buffer = Some(BufferAssignment::Removed);
    });
    on_commit_buffer_handler::<HeadlessState>(surface);
}

fn describe(toplevel: &ToplevelSurface) -> ToplevelSnapshot {
    let surface = toplevel.wl_surface();
    let (title, application_identifier) = names(surface);
    let size = committed_size(surface);
    ToplevelSnapshot::builder()
        .title(title)
        .application_identifier(application_identifier)
        .is_mapped(size.is_some())
        .size(size.map_or((0, 0), |size| (size.width, size.height)))
        .decoration_mode(decoration_mode(toplevel))
        .build()
}

pub(crate) fn decoration_mode(toplevel: &ToplevelSurface) -> DecorationMode {
    let committed =
        toplevel.with_committed_state(|state| state.and_then(|state| state.decoration_mode));
    match committed {
        Some(Mode::ServerSide) => DecorationMode::ServerSide,
        _ => DecorationMode::ClientSide,
    }
}

pub(crate) fn committed_size(surface: &WlSurface) -> Option<Size> {
    with_renderer_surface_state(surface, |state| state.surface_size())
        .flatten()
        .map(|size| Size::new(size.w.min(LARGEST_SIDE), size.h.min(LARGEST_SIDE)))
}

pub(crate) fn names(surface: &WlSurface) -> (String, String) {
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
