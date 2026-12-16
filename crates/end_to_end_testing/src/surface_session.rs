use std::iter::once;
use std::os::fd::AsFd;
use std::sync::Arc;

use bon::Builder;
use wayland_client::protocol::wl_compositor::{Request as CompositorRequest, WlCompositor};
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_shm_pool::Request as PoolRequest;
use wayland_client::protocol::wl_subcompositor::WlSubcompositor;
use wayland_client::{Proxy, WEnum};

use crate::client_events::ClientEvents;
use crate::connection_wait::ClientConnection;
use crate::ignored_events::{create_ignoring_events, create_keeping};
use crate::object_queue::ObjectQueue;
use crate::queue_states::QueueStates;
use crate::registry_watch::RegistryWatch;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::surface_ancestors::{SurfaceAncestors, ancestors_of};
use crate::surface_viewport::SurfaceViewport;
use crate::test_client_error::TestClientError;
use crate::test_subsurface::TestSubsurface;
use crate::test_surface::TestSurface;
use crate::viewporter_binding::ViewporterBinding;

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct SurfaceSession {
    queue: ObjectQueue<ClientEvents>,
    compositor: WlCompositor,
    subcompositor: WlSubcompositor,
    shared_memory: WlShm,
    viewporter: Option<Arc<ViewporterBinding>>,
    queue_states: QueueStates,
}

impl SurfaceSession {
    pub(crate) fn bind(
        connection: &ClientConnection,
        registry_watch: &RegistryWatch,
        queue_states: &QueueStates,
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
        queue_states.observe(&shared_memory);
        Ok(Self::builder()
            .queue(queue)
            .compositor(compositor)
            .subcompositor(subcompositor)
            .shared_memory(shared_memory)
            .maybe_viewporter(registry_watch.bind(&handle, 1..=1).ok().map(|viewporter| {
                Arc::new(
                    ViewporterBinding::builder()
                        .viewporter(viewporter)
                        .destroyed_on_drop(true)
                        .build(),
                )
            }))
            .queue_states(queue_states.clone())
            .build())
    }

    pub fn create_surface(&self) -> TestSurface {
        TestSurface {
            surface: create_ignoring_events(&self.compositor, CompositorRequest::CreateSurface {}),
            viewport: SurfaceViewport::sharing(self.viewporter.as_ref()),
        }
    }

    fn create_child_surface(&self, parent: &TestSurface) -> TestSurface {
        let ancestors: SurfaceAncestors = once(parent.surface.id())
            .chain(ancestors_of(&parent.surface))
            .collect();
        let request = CompositorRequest::CreateSurface {};
        TestSurface {
            surface: create_keeping(&self.compositor, request, ancestors),
            viewport: SurfaceViewport::sharing(self.viewporter.as_ref()),
        }
    }

    pub fn create_subsurface(&self, parent: &TestSurface) -> TestSubsurface {
        let surface = self.create_child_surface(parent);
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
        let request = PoolRequest::CreateBuffer {
            offset: 0,
            width,
            height,
            stride,
            format: WEnum::Value(Format::Argb8888),
        };
        let attached = create_ignoring_events(&pool, request);
        pool.destroy();
        surface.surface.attach(Some(&attached), 0, 0);
        surface.surface.damage(0, 0, i32::MAX, i32::MAX);
        surface.commit();
        self.queue_states.observe(&attached);
        Ok(())
    }

    pub fn roundtrip(&mut self) -> Result<(), TestClientError> {
        self.queue.roundtrip()
    }
}
