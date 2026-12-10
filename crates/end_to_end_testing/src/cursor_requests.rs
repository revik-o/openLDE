use std::io::Error as InputOutputError;

use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_pointer::WlPointer;
use wayland_client::protocol::wl_shm::Format;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
    Event as DeviceEvent, WpCursorShapeDeviceV1,
};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::{
    Event as ManagerEvent, WpCursorShapeManagerV1,
};

use crate::colour::Colour;
use crate::cursor_shape::CursorShape;
use crate::flush_requests::flush_requests;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::test_client_error::TestClientError;
use crate::window_dispatch::{WindowDispatch, missing_global};

const CURSOR_EDGE: u32 = 8;

pub(crate) type CursorSurface = Option<WlSurface>;

impl WindowDispatch {
    pub(crate) fn request_cursor_shape(
        &self,
        shape: CursorShape,
        queue: &QueueHandle<Self>,
    ) -> Result<(), TestClientError> {
        let manager = self
            .cursor_shape_manager()
            .ok_or_else(|| missing_global("wp_cursor_shape_manager_v1"))?;
        let pointer = self.cursor_pointer()?;
        let device = manager.get_pointer(pointer, queue, ());
        device.set_shape(self.pointer().serials().get(), shape.on_wire());
        device.destroy();
        flush_requests(pointer);
        Ok(())
    }

    pub(crate) fn request_hidden_cursor(&self) -> Result<(), TestClientError> {
        let pointer = self.cursor_pointer()?;
        pointer.set_cursor(self.pointer().serials().get(), None, 0, 0);
        flush_requests(pointer);
        Ok(())
    }

    pub(crate) fn request_cursor_surface(
        &mut self,
        queue: &QueueHandle<Self>,
    ) -> Result<(), TestClientError> {
        let (compositor, _) = self.surface_globals()?;
        let pointer = self.cursor_pointer()?;
        let surface = compositor.create_surface(queue, ());
        let buffer = self.cursor_buffer(queue)?;
        pointer.set_cursor(self.pointer().serials().get(), Some(&surface), 0, 0);
        surface.attach(Some(&buffer), 0, 0);
        surface.damage(0, 0, i32::MAX, i32::MAX);
        self.cursor_frames().request_callback(&surface);
        buffer.destroy();
        flush_requests(pointer);
        *self.cursor_surface_slot() = Some(surface);
        Ok(())
    }

    pub(crate) fn request_cursor_surface_destruction(&mut self) -> Result<(), TestClientError> {
        let surface = self.cursor_surface_slot().take().ok_or_else(|| {
            TestClientError::InputOutput(InputOutputError::other(
                "no cursor surface is left to destroy",
            ))
        })?;
        surface.destroy();
        flush_requests(self.cursor_pointer()?);
        Ok(())
    }

    fn cursor_buffer(&self, queue: &QueueHandle<Self>) -> Result<WlBuffer, TestClientError> {
        let backing = SharedMemoryBuffer::builder()
            .width(CURSOR_EDGE)
            .height(CURSOR_EDGE)
            .colour(Colour::opaque(255, 255, 255))
            .build()?;
        let (width, height) = backing.signed_dimensions()?;
        let stride = width
            .checked_mul(4)
            .ok_or(TestClientError::InvalidDimensions)?;
        let size = stride
            .checked_mul(height)
            .ok_or(TestClientError::InvalidDimensions)?;
        let pool = self
            .shared_memory()?
            .create_pool(backing.descriptor(), size, queue, ());
        let buffer = pool.create_buffer(0, width, height, stride, Format::Argb8888, queue, ());
        pool.destroy();
        Ok(buffer)
    }

    fn cursor_pointer(&self) -> Result<&WlPointer, TestClientError> {
        self.pointer()
            .wire_pointer()
            .ok_or_else(|| missing_global("wl_pointer"))
    }
}

macro_rules! ignore_events {
    ($proxy:ty, $event:ty) => {
        impl Dispatch<$proxy, ()> for WindowDispatch {
            fn event(
                _state: &mut Self,
                _proxy: &$proxy,
                _event: $event,
                _data: &(),
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
            }
        }
    };
}

ignore_events!(WpCursorShapeManagerV1, ManagerEvent);
ignore_events!(WpCursorShapeDeviceV1, DeviceEvent);
