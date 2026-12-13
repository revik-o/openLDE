use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};
use openlde_end_to_end_testing::{
    Colour, SharedMemoryBuffer, SurfaceSession, TestClient, TestClientError, TestSubsurface,
    TestSurface, TestWindow,
};
use openlde_window_management::Rectangle;

use crate::{LEFT_BUTTON, geometries, move_into_corner, open_pointed_window};

pub const CHILD_POSITION: (i32, i32) = (20, 20);

#[derive(Builder)]
pub struct WindowWithSubsurface {
    pub client: TestClient,
    pub window: TestWindow,
    pub geometry: Rectangle,
    session: SurfaceSession,
    parent: TestSurface,
    child: TestSubsurface,
}

impl WindowWithSubsurface {
    pub fn open(running: &RunningCompositor) -> Option<Self> {
        let mut client = TestClient::connect(running.socket_path()).ok()?;
        let window = open_pointed_window(&mut client, "Parent").ok()?;
        let [geometry] = geometries(running).ok()?[..] else {
            return None;
        };
        let session = client.surface_session().ok()?;
        let parent = window.surface();
        let child = session.create_subsurface(&parent);
        commit_child_buffer(&session, &child).ok()?;
        let mut scene = Self::builder()
            .client(client)
            .window(window)
            .geometry(geometry)
            .session(session)
            .parent(parent)
            .child(child)
            .build();
        scene.move_child_to(CHILD_POSITION);
        scene.settle(running)?;
        Some(scene)
    }

    pub fn move_child_to(&self, position: (i32, i32)) {
        self.child.set_position(position);
        self.parent.commit();
    }

    pub fn hold_button_at(
        &self,
        running: &RunningCompositor,
        offset: (i32, i32),
    ) -> Result<(), CompositorError> {
        move_into_corner(running, self.geometry, offset)?;
        running.press_pointer_button(LEFT_BUTTON)
    }

    pub fn settle(&mut self, running: &RunningCompositor) -> Option<()> {
        running.window_list_snapshot().ok()?;
        self.session.roundtrip().ok()?;
        self.client.dispatch_pending().ok()
    }
}

fn commit_child_buffer(
    session: &SurfaceSession,
    child: &TestSubsurface,
) -> Result<(), TestClientError> {
    let buffer = SharedMemoryBuffer::builder()
        .width(40)
        .height(30)
        .colour(Colour::opaque(20, 140, 90))
        .build()?;
    session.commit_buffer(child.surface(), &buffer)
}
