use std::os::fd::AsFd;

use bon::Builder;
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::{Connection, EventQueue};

use crate::client_events::ClientEvents;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::test_client_error::TestClientError;
use crate::test_subsurface::TestSubsurface;
use crate::test_surface::TestSurface;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct SurfaceSession {
    queue: EventQueue<ClientEvents>,
    compositor: WlCompositor,
    subcompositor: WlSubcompositor,
    shared_memory: WlShm,
}

impl SurfaceSession {
    pub(crate) fn bind(connection: &Connection) -> Result<Self, TestClientError> {
        let (globals, queue) =
            registry_queue_init::<ClientEvents>(connection).map_err(TestClientError::Registry)?;
        let handle = queue.handle();
        let compositor = globals
            .bind(&handle, 1..=6, ())
            .map_err(TestClientError::Binding)?;
        let subcompositor = globals
            .bind(&handle, 1..=1, ())
            .map_err(TestClientError::Binding)?;
        let shared_memory = globals
            .bind(&handle, 1..=1, ())
            .map_err(TestClientError::Binding)?;
        Ok(Self::builder()
            .queue(queue)
            .compositor(compositor)
            .subcompositor(subcompositor)
            .shared_memory(shared_memory)
            .build())
    }

    pub fn create_surface(&self) -> TestSurface {
        TestSurface {
            surface: self.compositor.create_surface(&self.queue.handle(), ()),
        }
    }

    pub fn create_subsurface(&self, parent: &TestSurface) -> TestSubsurface {
        let surface = self.create_surface();
        let role = self.subcompositor.get_subsurface(
            &surface.surface,
            &parent.surface,
            &self.queue.handle(),
            (),
        );
        TestSubsurface { surface, role }
    }

    pub fn commit_buffer(
        &self,
        surface: &TestSurface,
        buffer: &SharedMemoryBuffer,
    ) -> Result<(), TestClientError> {
        let (width, height) = buffer.signed_dimensions()?;
        let stride = width * 4;
        let handle = self.queue.handle();
        let pool =
            self.shared_memory
                .create_pool(buffer.file.as_fd(), stride * height, &handle, ());
        let attached = pool.create_buffer(0, width, height, stride, Format::Argb8888, &handle, ());
        pool.destroy();
        surface.surface.attach(Some(&attached), 0, 0);
        surface.surface.damage(0, 0, width, height);
        surface.commit();
        Ok(())
    }

    pub fn roundtrip(&mut self) -> Result<(), TestClientError> {
        self.queue
            .roundtrip(&mut ClientEvents)
            .map_err(TestClientError::Dispatch)?;
        Ok(())
    }
}
