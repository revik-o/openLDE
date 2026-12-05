use std::any::Any;
use std::os::fd::AsFd;
use std::sync::{Arc, Weak};

use bon::Builder;
use wayland_client::Proxy;
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;

use crate::client_events::ClientEvents;
use crate::connection_wait::ClientConnection;
use crate::object_queue::ObjectQueue;
use crate::registry_watch::RegistryWatch;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::test_client_error::TestClientError;
use crate::test_subsurface::TestSubsurface;
use crate::test_surface::TestSurface;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct SurfaceSession {
    queue: ObjectQueue<ClientEvents>,
    compositor: WlCompositor,
    subcompositor: WlSubcompositor,
    shared_memory: WlShm,
}

impl SurfaceSession {
    pub(crate) fn bind(
        connection: &ClientConnection,
        registry_watch: &RegistryWatch,
    ) -> Result<Self, TestClientError> {
        registry_watch.refresh(connection)?;
        let queue = ObjectQueue::new(connection, ClientEvents);
        let handle = queue.handle();
        let compositor = registry_watch
            .bind(&handle, 1..=6)
            .map_err(TestClientError::Binding)?;
        let subcompositor = registry_watch
            .bind(&handle, 1..=1)
            .map_err(TestClientError::Binding)?;
        let shared_memory = registry_watch
            .bind(&handle, 1..=1)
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
        self.queue.roundtrip()
    }

    pub(crate) fn queue_state(&self) -> Option<Weak<dyn Any + Send + Sync>> {
        let object_data = Arc::clone(self.shared_memory.object_data()?);
        let state: Arc<dyn Any + Send + Sync> = object_data;
        Some(Arc::downgrade(&state))
    }
}
