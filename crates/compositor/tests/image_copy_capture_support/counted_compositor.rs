use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use openlde_compositor::Compositor;

use crate::temporary_compositor::{TemporaryCompositor, temporary_directory};

pub fn start_counted_compositor(
    name: &str,
    presented_passes: &Arc<AtomicUsize>,
) -> Option<TemporaryCompositor> {
    let directory = temporary_directory(name).ok()?;
    let counter = Arc::clone(presented_passes);
    let observer = Box::new(move |_: Instant| {
        counter.fetch_add(1, Ordering::SeqCst);
    });
    let compositor = Compositor::builder()
        .runtime_directory(directory.path().to_path_buf())
        .socket_name("wayland")
        .frame_observer(observer)
        .build();
    TemporaryCompositor::start(compositor, directory).ok()
}
