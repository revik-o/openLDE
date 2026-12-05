use std::sync::{Mutex, PoisonError};

use wayland_protocols::xdg::shell::server::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::server::xdg_toplevel::XdgToplevel;
use wayland_server::protocol::wl_buffer::WlBuffer;
use wayland_server::protocol::wl_surface::{Request, WlSurface};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, Resource, Weak};

use super::ServerState;
use super::buffer_data::BufferData;
use super::committed_buffer::CommittedBuffer;
use super::ignored::Ignored;

type UnconfiguredRole = (Weak<XdgSurface>, XdgToplevel);

#[derive(Default)]
pub struct SurfaceData {
    attached: Mutex<Option<BufferData>>,
    unconfigured_role: Mutex<Option<UnconfiguredRole>>,
}

impl SurfaceData {
    pub fn assign_toplevel(&self, shell_surface: &XdgSurface, toplevel: XdgToplevel) {
        *self
            .unconfigured_role
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some((shell_surface.downgrade(), toplevel));
    }

    fn attach(&self, buffer: Option<&WlBuffer>) {
        *self.attached.lock().unwrap_or_else(PoisonError::into_inner) =
            buffer.and_then(|buffer| buffer.data::<BufferData>().cloned());
    }

    fn commit(&self) -> Option<CommittedBuffer> {
        let attached = self
            .attached
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(buffer) = attached {
            return buffer.read();
        }
        self.configure();
        None
    }

    fn configure(&self) {
        let role = self
            .unconfigured_role
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some((shell_surface, toplevel)) = role
            && let Ok(shell_surface) = shell_surface.upgrade()
        {
            toplevel.configure(0, 0, Vec::new());
            shell_surface.configure(1);
        }
    }
}

impl Dispatch<WlSurface, SurfaceData> for ServerState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _resource: &WlSurface,
        request: Request,
        data: &SurfaceData,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        match request {
            Request::Attach { buffer, .. } => {
                data.attach(buffer.as_ref());
                state.late_events.buffers.extend(buffer);
            }
            Request::Frame { callback } => {
                let callback = data_initializer.init(callback, Ignored);
                state.frame_callbacks.push(callback);
            }
            Request::Commit => {
                if let Some(committed) = data.commit() {
                    state.record(committed);
                }
            }
            _ => {}
        }
    }
}
