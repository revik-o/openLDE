use bon::Builder;
use wayland_server::WEnum;
use wayland_server::protocol::wl_shm::Format;

#[derive(Builder)]
pub struct CommittedBuffer {
    pub size: (i32, i32),
    pub format: WEnum<Format>,
    pub pixels: Vec<u8>,
}
