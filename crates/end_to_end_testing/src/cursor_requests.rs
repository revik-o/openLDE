use std::io::Error as InputOutputError;

use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::protocol::wl_pointer::WlPointer;
use wayland_client::protocol::wl_shm::Format;
use wayland_client::protocol::wl_subcompositor::{Event as SubcompositorEvent, WlSubcompositor};
use wayland_client::protocol::wl_subsurface::{Event as SubsurfaceEvent, WlSubsurface};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
    Event as DeviceEvent, WpCursorShapeDeviceV1,
};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::{
    Event as ManagerEvent, WpCursorShapeManagerV1,
};

use crate::colour::Colour;
use crate::cursor_badge::CursorBadge;
use crate::cursor_image::CursorImage;
use crate::cursor_membership::CursorMembership;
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
        let image = CursorImage::builder()
            .size((CURSOR_EDGE, CURSOR_EDGE))
            .hotspot((0, 0))
            .build();
        self.request_cursor_image(image, queue)
    }

    pub(crate) fn request_cursor_image(
        &mut self,
        image: CursorImage,
        queue: &QueueHandle<Self>,
    ) -> Result<(), TestClientError> {
        let (compositor, _) = self.surface_globals()?;
        let pointer = self.cursor_pointer()?;
        let surface = compositor.create_surface(queue, CursorMembership::default());
        let buffer = self.cursor_buffer(image.size, queue)?;
        let (x, y) = image.hotspot;
        pointer.set_cursor(self.pointer().serials().get(), Some(&surface), x, y);
        surface.attach(Some(&buffer), 0, 0);
        surface.damage(0, 0, i32::MAX, i32::MAX);
        let badge = image
            .badge
            .map(|badge| self.create_cursor_badge((badge, &surface), queue))
            .transpose()?;
        self.cursor_frames().request_callback(&surface);
        buffer.destroy();
        flush_requests(pointer);
        *self.cursor_surface_slot() = Some(surface);
        *self.cursor_badge_slot() = badge;
        Ok(())
    }

    pub(crate) fn request_cursor_surface_destruction(&mut self) -> Result<(), TestClientError> {
        let surface = self
            .cursor_surface_slot()
            .take()
            .ok_or_else(|| missing_cursor_surface("no cursor surface is left to destroy"))?;
        surface.destroy();
        flush_requests(self.cursor_pointer()?);
        Ok(())
    }

    pub(crate) fn request_cursor_presentation_feedback(&mut self) -> Result<(), TestClientError> {
        let surface = self.cursor_surface_slot().clone().ok_or_else(|| {
            missing_cursor_surface("no cursor surface can ask for presentation feedback")
        })?;
        self.cursor_frames().request_feedback(&surface);
        flush_requests(self.cursor_pointer()?);
        Ok(())
    }

    fn create_cursor_badge(
        &self,
        (badge, cursor): (CursorBadge, &WlSurface),
        queue: &QueueHandle<Self>,
    ) -> Result<WlSurface, TestClientError> {
        let (compositor, _) = self.surface_globals()?;
        let surface = compositor.create_surface(queue, CursorMembership::default());
        let role = self
            .subcompositor()
            .ok_or_else(|| missing_global("wl_subcompositor"))?
            .get_subsurface(&surface, cursor, queue, ());
        let (x, y) = badge.position;
        role.set_position(x, y);
        let buffer = self.cursor_buffer(badge.size, queue)?;
        surface.attach(Some(&buffer), 0, 0);
        surface.damage(0, 0, i32::MAX, i32::MAX);
        surface.commit();
        buffer.destroy();
        Ok(surface)
    }

    fn cursor_buffer(
        &self,
        (width, height): (u32, u32),
        queue: &QueueHandle<Self>,
    ) -> Result<WlBuffer, TestClientError> {
        let backing = SharedMemoryBuffer::builder()
            .width(width)
            .height(height)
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

fn missing_cursor_surface(reason: &'static str) -> TestClientError {
    TestClientError::InputOutput(InputOutputError::other(reason))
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

ignore_events!(WlSubcompositor, SubcompositorEvent);
ignore_events!(WlSubsurface, SubsurfaceEvent);
ignore_events!(WpCursorShapeManagerV1, ManagerEvent);
ignore_events!(WpCursorShapeDeviceV1, DeviceEvent);
