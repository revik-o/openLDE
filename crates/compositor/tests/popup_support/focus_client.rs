use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use openlde_end_to_end_testing::OPEN_WINDOW_DEADLINE;
use tempfile::tempfile;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, EventQueue, QueueHandle};
use wayland_protocols::xdg::shell::client::xdg_popup::XdgPopup;
use wayland_protocols::xdg::shell::client::xdg_surface::XdgSurface;
use wayland_protocols::xdg::shell::client::xdg_wm_base::XdgWmBase;

use super::focus_events::FocusEvents;
use crate::registry_support::GlobalNames;

const POLL_INTERVAL: Duration = Duration::from_millis(5);
const WINDOW_SIDE: i32 = 100;
const BYTES_PER_PIXEL: i32 = 4;

#[derive(Builder)]
pub struct FocusClient {
    queue: EventQueue<FocusEvents>,
    events: FocusEvents,
    compositor: WlCompositor,
    shell: XdgWmBase,
    seat: WlSeat,
    window: XdgSurface,
}

impl FocusClient {
    pub fn with_focused_window(socket_path: &Path) -> Option<Self> {
        let stream = UnixStream::connect(socket_path).ok()?;
        let connection = Connection::from_socket(stream).ok()?;
        let globals = GlobalNames::collect(&connection)?;
        let queue = connection.new_event_queue::<FocusEvents>();
        let handle = queue.handle();
        let compositor: WlCompositor = globals.bind(&handle, 4)?;
        let shell: XdgWmBase = globals.bind(&handle, 1)?;
        let seat: WlSeat = globals.bind(&handle, 5)?;
        let buffer = blank_buffer(&globals.bind(&handle, 1)?, &handle)?;
        seat.get_keyboard(&handle, ());
        let surface = compositor.create_surface(&handle, ());
        let events = FocusEvents::builder()
            .labels(vec![(surface.clone(), "window")])
            .build();
        let window = shell.get_xdg_surface(&surface, &handle, ());
        window.get_toplevel(&handle, ());
        surface.commit();
        let mut client = Self::builder()
            .queue(queue)
            .events(events)
            .compositor(compositor)
            .shell(shell)
            .seat(seat)
            .window(window)
            .build();
        client.wait_until(|events| events.configured)?;
        surface.attach(Some(&buffer), 0, 0);
        surface.commit();
        client.wait_until(|events| !events.history.is_empty())?;
        Some(client)
    }

    pub fn request_popup(
        &mut self,
        (label, grab): (&'static str, bool),
    ) -> Option<(XdgPopup, XdgSurface, WlSurface)> {
        let handle = self.queue.handle();
        let surface = self.compositor.create_surface(&handle, ());
        self.events.labels.push((surface.clone(), label));
        let shell_surface = self.shell.get_xdg_surface(&surface, &handle, ());
        let positioner = self.shell.create_positioner(&handle, ());
        positioner.set_size(80, 50);
        positioner.set_anchor_rect(0, 0, 10, 10);
        let popup = shell_surface.get_popup(Some(&self.window), &positioner, &handle, ());
        positioner.destroy();
        if grab {
            popup.grab(&self.seat, self.events.latest_enter_serial?);
        }
        surface.commit();
        Some((popup, shell_surface, surface))
    }

    pub fn settle(&mut self) -> Option<()> {
        self.queue.roundtrip(&mut self.events).ok()?;
        self.queue.roundtrip(&mut self.events).ok()?;
        Some(())
    }

    pub fn focus_history(&self) -> Vec<Option<&'static str>> {
        self.events.history.clone()
    }

    fn wait_until(&mut self, reached: impl Fn(&FocusEvents) -> bool) -> Option<()> {
        let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
        while !reached(&self.events) {
            if Instant::now() > deadline {
                return None;
            }
            sleep(POLL_INTERVAL);
            self.settle()?;
        }
        Some(())
    }
}

pub fn destroy_popup((popup, shell_surface, surface): (XdgPopup, XdgSurface, WlSurface)) {
    popup.destroy();
    shell_surface.destroy();
    surface.destroy();
}

fn blank_buffer(shared_memory: &WlShm, handle: &QueueHandle<FocusEvents>) -> Option<WlBuffer> {
    let stride = WINDOW_SIDE * BYTES_PER_PIXEL;
    let length = stride * WINDOW_SIDE;
    let file: File = tempfile().ok()?;
    file.set_len(u64::try_from(length).ok()?).ok()?;
    let pool = shared_memory.create_pool(file.as_fd(), length, handle, ());
    let buffer = pool.create_buffer(
        0,
        WINDOW_SIDE,
        WINDOW_SIDE,
        stride,
        Format::Xrgb8888,
        handle,
        (),
    );
    pool.destroy();
    Some(buffer)
}
