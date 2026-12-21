use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_callback::{Event as CallbackEvent, WlCallback};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, event_created_child};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{
        EVT_CREATED_OPCODE, Event as ParametersEvent, ZwpLinuxBufferParamsV1,
    },
    zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{Event as SurfaceEvent, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::{Event as ShellEvent, XdgWmBase},
};

#[derive(Default)]
pub struct ClientEvents {
    pub buffer: Option<WlBuffer>,
    pub frame_done: bool,
}

impl Dispatch<WlCallback, ()> for ClientEvents {
    fn event(
        events: &mut Self,
        _callback: &WlCallback,
        event: CallbackEvent,
        (): &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        if matches!(event, CallbackEvent::Done { .. }) {
            events.frame_done = true;
        }
    }
}

delegate_noop!(ClientEvents: ignore WlCompositor);
delegate_noop!(ClientEvents: ignore WlSurface);
delegate_noop!(ClientEvents: ignore WlBuffer);
delegate_noop!(ClientEvents: ignore ZwpLinuxDmabufV1);
delegate_noop!(ClientEvents: ignore XdgToplevel);

impl Dispatch<XdgWmBase, ()> for ClientEvents {
    fn event(
        _: &mut Self,
        shell: &XdgWmBase,
        event: ShellEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ShellEvent::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, ()> for ClientEvents {
    fn event(
        _events: &mut Self,
        surface: &XdgSurface,
        event: SurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        let SurfaceEvent::Configure { serial } = event else {
            return;
        };
        surface.ack_configure(serial);
    }
}

impl Dispatch<ZwpLinuxBufferParamsV1, ()> for ClientEvents {
    fn event(
        events: &mut Self,
        _parameters: &ZwpLinuxBufferParamsV1,
        answer: ParametersEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        events.buffer = match answer {
            ParametersEvent::Created { buffer } => Some(buffer),
            _ => None,
        };
    }

    event_created_child!(ClientEvents, ZwpLinuxBufferParamsV1, [
        EVT_CREATED_OPCODE => (WlBuffer, ()),
    ]);
}
