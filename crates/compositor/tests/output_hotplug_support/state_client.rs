use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use openlde_compositor::RunningCompositor;
use wayland_client::protocol::{
    wl_buffer::WlBuffer,
    wl_compositor::WlCompositor,
    wl_pointer::{ButtonState, Event as PointerEvent, WlPointer},
    wl_seat::WlSeat,
    wl_shm::WlShm,
    wl_shm_pool::WlShmPool,
    wl_surface::WlSurface,
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::shell::client::xdg_surface::{Event as ShellSurfaceEvent, XdgSurface};
use wayland_protocols::xdg::shell::client::xdg_toplevel::{
    Event as ToplevelEvent, State as ToplevelState, XdgToplevel,
};
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use super::window_driver::LEFT_BUTTON;
use crate::buffer_support::attach_buffer;
use crate::registry_support::GlobalNames;
use crate::toplevel_support::{NewToplevel, create_toplevel};

const SIZE: (i32, i32) = (200, 100);

type ClientResult<Value> = Result<Value, Box<dyn Error>>;
type Size = Option<(i32, i32)>;

#[derive(Builder, Default)]
struct StateEvents {
    press_serial: Option<u32>,
    acknowledgements: u32,
    size: Size,
    maximized: bool,
}

#[derive(Builder)]
#[builder(builder_type(vis = ""), start_fn(vis = ""))]
pub struct StateClient {
    queue: EventQueue<StateEvents>,
    events: StateEvents,
    objects: NewToplevel,
    seat: WlSeat,
}

impl StateClient {
    pub fn open(socket_path: &Path, title: &str) -> ClientResult<Self> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<StateEvents>();
        let objects = create_toplevel(&connection, &queue)?;
        let globals = GlobalNames::collect(&connection).ok_or("no registry")?;
        let seat: WlSeat = globals.bind(&queue.handle(), 1).ok_or("no wl_seat")?;
        let _pointer = seat.get_pointer(&queue.handle(), ());
        objects.toplevel.set_title(title.to_owned());
        let mut client = Self::builder()
            .queue(queue)
            .events(StateEvents::default())
            .objects(objects)
            .seat(seat)
            .build();
        client.map()?;
        Ok(client)
    }

    pub fn latest_configure(&self) -> (Size, bool) {
        (self.events.size, self.events.maximized)
    }

    pub fn settle(&mut self) -> ClientResult<()> {
        (0..2).try_for_each(|_| {
            self.queue.roundtrip(&mut self.events)?;
            Ok(())
        })
    }

    pub fn drag_right(
        &mut self,
        running: &RunningCompositor,
        (title, distance): (&str, i32),
    ) -> Option<()> {
        let frame = running.window_frame(title).ok()??;
        let x = f64::from(frame.x + frame.width / 2);
        let y = f64::from(frame.y + frame.height / 2);
        running.move_pointer_to(x, y).ok()?;
        running.press_pointer_button(LEFT_BUTTON).ok()?;
        self.settle().ok()?;
        let serial = self.events.press_serial?;
        self.objects.toplevel._move(&self.seat, serial);
        self.settle().ok()?;
        running.move_pointer_to(x + f64::from(distance), y).ok()?;
        running.release_pointer_button(LEFT_BUTTON).ok()?;
        self.settle().ok()
    }

    fn map(&mut self) -> ClientResult<()> {
        self.objects.surface.commit();
        self.settle()?;
        if self.events.acknowledgements == 0 {
            return Err("no configure to acknowledge".into());
        }
        let (width, height) = SIZE;
        self.objects
            .shell_surface
            .set_window_geometry(0, 0, width, height);
        let shown = (&self.objects.shared_memory, &self.objects.surface);
        attach_buffer(shown, &self.queue.handle(), SIZE)?;
        self.objects.surface.commit();
        self.settle()
    }
}

impl Dispatch<XdgSurface, ()> for StateEvents {
    fn event(
        events: &mut Self,
        surface: &XdgSurface,
        event: ShellSurfaceEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ShellSurfaceEvent::Configure { serial } = event {
            surface.ack_configure(serial);
            events.acknowledgements += 1;
        }
    }
}

impl Dispatch<XdgToplevel, ()> for StateEvents {
    fn event(
        events: &mut Self,
        _toplevel: &XdgToplevel,
        event: ToplevelEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let ToplevelEvent::Configure {
            width,
            height,
            states,
        } = event
        {
            let maximized = u32::from(ToplevelState::Maximized).to_ne_bytes();
            events.size = Some((width, height));
            events.maximized = states.as_chunks::<4>().0.contains(&maximized);
        }
    }
}

impl Dispatch<WlPointer, ()> for StateEvents {
    fn event(
        events: &mut Self,
        _pointer: &WlPointer,
        event: PointerEvent,
        _data: &(),
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        if let PointerEvent::Button {
            serial,
            button: LEFT_BUTTON,
            state: WEnum::Value(ButtonState::Pressed),
            ..
        } = event
        {
            events.press_serial = Some(serial);
        }
    }
}

delegate_noop!(StateEvents: ignore WlBuffer);
delegate_noop!(StateEvents: ignore WlCompositor);
delegate_noop!(StateEvents: ignore WlSeat);
delegate_noop!(StateEvents: ignore WlShm);
delegate_noop!(StateEvents: ignore WlShmPool);
delegate_noop!(StateEvents: ignore WlSurface);
delegate_noop!(StateEvents: ignore XdgWmBase);
