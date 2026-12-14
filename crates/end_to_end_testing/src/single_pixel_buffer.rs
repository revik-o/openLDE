use std::sync::Arc;

use wayland_client::Proxy;
use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_protocols::wp::single_pixel_buffer::v1::client::wp_single_pixel_buffer_manager_v1::{
    Request as ManagerRequest, WpSinglePixelBufferManagerV1,
};

use crate::client_events::ClientEvents;
use crate::colour::Colour;
use crate::connection_wait::ClientConnection;
use crate::object_queue::ObjectQueue;
use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;
use crate::test_surface::TestSurface;
use crate::window_dispatch::missing_global;

const CHANNEL_SPREAD: u32 = 0x0101_0101;

pub(crate) struct DestroyedOnRelease;

pub(crate) fn attach_single_pixel(
    (connection, registry_watch): (&ClientConnection, &RegistryWatch),
    surface: &TestSurface,
    colour: Colour,
) -> Result<(), TestClientError> {
    registry_watch.refresh(connection)?;
    let queue = ObjectQueue::new(connection, ClientEvents);
    let manager: WpSinglePixelBufferManagerV1 = registry_watch
        .bind(&queue.handle(), 1..=1)
        .map_err(|_| missing_global("wp_single_pixel_buffer_manager_v1"))?;
    let [blue, green, red, alpha] = colour
        .pixel
        .map(|channel| u32::from(channel) * CHANNEL_SPREAD);
    let request = ManagerRequest::CreateU32RgbaBuffer {
        r: red,
        g: green,
        b: blue,
        a: alpha,
    };
    let buffer: WlBuffer = manager
        .send_constructor(request, Arc::new(DestroyedOnRelease))
        .unwrap_or_else(|_| WlBuffer::inert(manager.backend().clone()));
    manager.destroy();
    surface.surface.attach(Some(&buffer), 0, 0);
    surface.surface.damage(0, 0, i32::MAX, i32::MAX);
    Ok(())
}
