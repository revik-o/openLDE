use wayland_client::Proxy;

pub(crate) fn flush_requests(proxy: &impl Proxy) {
    if let Some(backend) = proxy.backend().upgrade() {
        let _ = backend.flush();
    }
}
