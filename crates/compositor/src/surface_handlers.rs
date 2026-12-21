use std::mem::take;
use std::sync::OnceLock;

use smithay::backend::renderer::utils::{RendererSurfaceStateUserData, on_commit_buffer_handler};
use smithay::reexports::wayland_server::protocol::wl_buffer::WlBuffer;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DisplayHandle};
use smithay::wayland::buffer::BufferHandler;
use smithay::wayland::compositor::{
    CompositorClientState, CompositorHandler, CompositorState, SubsurfaceCachedState,
    add_pre_commit_hook, get_parent, is_sync_subsurface, with_states,
};
use smithay::wayland::presentation::{
    PresentationFeedbackCachedState, PresentationFeedbackCallback,
};
use smithay::wayland::shm::{ShmHandler, ShmState};

use crate::compositor_state::HeadlessState;
use crate::dmabuf_readiness::wait_for_readable_buffer;
use crate::drm_syncobj::wait_for_acquire_point;
use crate::headless_client::HeadlessClient;
use crate::popup_placement::popup_parent;
use crate::{SurfaceIdentifier, SurfaceSnapshot};

impl BufferHandler for HeadlessState {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl CompositorHandler for HeadlessState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        static FALLBACK: OnceLock<CompositorClientState> = OnceLock::new();
        client.get_data::<HeadlessClient>().map_or_else(
            || FALLBACK.get_or_init(CompositorClientState::default),
            |client_state| &client_state.compositor,
        )
    }

    fn new_surface(&mut self, surface: &WlSurface) {
        let identifier = SurfaceIdentifier(self.next_identifier);
        self.next_identifier += 1;
        self.surfaces.insert(surface.clone(), identifier);
        add_pre_commit_hook::<Self, _>(surface, discard_superseded_feedback);
        add_pre_commit_hook::<Self, _>(surface, wait_for_acquire_point);
        add_pre_commit_hook::<Self, _>(surface, wait_for_readable_buffer);
    }

    fn commit(&mut self, surface: &WlSurface) {
        self.note_toplevel_commit(surface);
        on_commit_buffer_handler::<Self>(surface);
        self.send_initial_popup_configure(surface);
        self.follow_mapping(surface);
        self.refresh_pointer_focus();
    }

    fn destroyed(&mut self, surface: &WlSurface) {
        self.surfaces.remove(surface);
        self.leave_window_list(surface);
    }
}

impl ShmHandler for HeadlessState {
    fn shm_state(&self) -> &ShmState {
        &self.shared_memory
    }
}

impl HeadlessState {
    pub(crate) fn surface_snapshots(&self) -> Vec<SurfaceSnapshot> {
        self.surfaces
            .iter()
            .map(|(surface, identifier)| {
                let popup_parent = popup_parent(surface);
                let parent = get_parent(surface).or_else(|| popup_parent.clone());
                let parent_identifier = parent
                    .as_ref()
                    .and_then(|parent| self.surfaces.get(parent))
                    .copied();
                let offset = match popup_parent {
                    Some(_) => self.windows.surface_origin(surface).unwrap_or_default(),
                    None => parent.map_or((0, 0), |_| surface_offset(surface)),
                };
                SurfaceSnapshot::builder()
                    .identifier(*identifier)
                    .maybe_buffer_size(surface_buffer_size(surface))
                    .maybe_parent(parent_identifier)
                    .offset(offset)
                    .build()
            })
            .collect()
    }
}

pub(crate) fn surface_offset(surface: &WlSurface) -> (i32, i32) {
    with_states(surface, |states| {
        let location = states
            .cached_state
            .get::<SubsurfaceCachedState>()
            .current()
            .location;
        (location.x, location.y)
    })
}

fn surface_buffer_size(surface: &WlSurface) -> Option<(i32, i32)> {
    with_states(surface, |states| {
        states
            .data_map
            .get::<RendererSurfaceStateUserData>()
            .and_then(|state| state.lock().ok())
            .and_then(|state| state.buffer_size())
            .map(|size| (size.w, size.h))
    })
}

fn discard_superseded_feedback(_state: &mut HeadlessState, _: &DisplayHandle, surface: &WlSurface) {
    if !is_sync_subsurface(surface) {
        with_states(surface, |states| {
            take(
                &mut states
                    .cached_state
                    .get::<PresentationFeedbackCachedState>()
                    .current()
                    .callbacks,
            )
            .into_iter()
            .for_each(PresentationFeedbackCallback::discarded);
        });
    }
}
