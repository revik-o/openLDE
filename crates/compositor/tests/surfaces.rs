use std::fs::create_dir_all;
use std::path::Path;

use openlde_compositor::{Compositor, CompositorError, RunningCompositor, SurfaceSnapshot};
use openlde_end_to_end_testing::{
    Colour, SharedMemoryBuffer, SurfaceSession, TestClient, TestClientError, TestSurface,
};

const PARENT_SIZE: (i32, i32) = (64, 48);
const CHILD_SIZE: (i32, i32) = (16, 8);

fn start_compositor(name: &str) -> Result<RunningCompositor, CompositorError> {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    create_dir_all(&runtime_directory).map_err(|_| CompositorError::Unavailable)?;
    Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name("wayland")
        .build()
        .start_headless()
}

fn open_session(running: &RunningCompositor) -> Result<SurfaceSession, TestClientError> {
    TestClient::connect(running.socket_path())?.surface_session()
}

fn commit_buffer_of_size(
    session: &SurfaceSession,
    surface: &TestSurface,
    size: (i32, i32),
) -> Result<(), TestClientError> {
    let (width, height) = size;
    let buffer = SharedMemoryBuffer::builder()
        .width(width.unsigned_abs())
        .height(height.unsigned_abs())
        .colour(Colour::opaque(12, 34, 56))
        .build()?;
    session.commit_buffer(surface, &buffer)
}

fn snapshot_with_buffer_size(
    snapshots: &[SurfaceSnapshot],
    size: (i32, i32),
) -> Option<&SurfaceSnapshot> {
    snapshots
        .iter()
        .find(|snapshot| snapshot.buffer_size() == Some(size))
}

#[test]
fn committed_shm_buffer_is_tracked() {
    let running = start_compositor("buffer").expect("start headless compositor");
    let mut session = open_session(&running).expect("open surface session");
    let surface = session.create_surface();
    commit_buffer_of_size(&session, &surface, PARENT_SIZE).expect("commit buffer");
    session.roundtrip().expect("compositor accepts the commit");

    let snapshots = running.surface_snapshots().expect("read snapshots");

    let buffer_sizes: Vec<_> = snapshots.iter().map(SurfaceSnapshot::buffer_size).collect();
    assert_eq!(
        buffer_sizes,
        [Some(PARENT_SIZE)],
        "the one surface must be tracked with the size of its committed buffer"
    );
    running.stop().expect("stop compositor");
}

#[test]
fn subsurface_follows_parent_position() {
    let running = start_compositor("tree").expect("start headless compositor");
    let mut session = open_session(&running).expect("open surface session");
    let parent_surface = session.create_surface();
    let subsurface = session.create_subsurface(&parent_surface);
    commit_buffer_of_size(&session, subsurface.surface(), CHILD_SIZE).expect("commit child");
    subsurface.set_position((12, -7));
    commit_buffer_of_size(&session, &parent_surface, PARENT_SIZE).expect("commit parent");
    session.roundtrip().expect("compositor accepts the commits");

    let snapshots = running.surface_snapshots().expect("read snapshots");

    let parent = snapshot_with_buffer_size(&snapshots, PARENT_SIZE);
    let child = snapshot_with_buffer_size(&snapshots, CHILD_SIZE);
    assert_eq!(
        parent.map(|snapshot| (snapshot.parent(), snapshot.offset())),
        Some((None, (0, 0))),
        "the parent surface must be tracked as a root at no offset"
    );
    assert_eq!(
        child.map(|snapshot| (snapshot.parent(), snapshot.offset())),
        Some((parent.map(SurfaceSnapshot::identifier), (12, -7))),
        "the subsurface must be tracked under its parent at the requested position"
    );
    assert_ne!(
        child.map(SurfaceSnapshot::identifier),
        parent.map(SurfaceSnapshot::identifier),
        "each surface must have its own identifier"
    );
    running.stop().expect("stop compositor");
}
