use std::fs::File;
use std::os::unix::fs::FileExt;
use std::sync::Arc;

use bon::Builder;
use wayland_server::protocol::wl_buffer::{Request, WlBuffer};
use wayland_server::protocol::wl_shm::Format;
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle, WEnum};

use super::ServerState;
use super::committed_buffer::CommittedBuffer;

#[derive(Builder, Clone)]
pub struct BufferData {
    file: Arc<File>,
    offset: i32,
    size: (i32, i32),
    stride: i32,
    format: WEnum<Format>,
}

impl BufferData {
    pub fn read(&self) -> Option<CommittedBuffer> {
        let (width, height) = self.size;
        let row_length = usize::try_from(width).ok()?.checked_mul(4)?;
        let rows = (0..height)
            .map(|row| self.read_row(row, row_length))
            .collect::<Option<Vec<_>>>()?;
        Some(
            CommittedBuffer::builder()
                .size(self.size)
                .format(self.format)
                .pixels(rows.concat())
                .build(),
        )
    }

    fn read_row(&self, row: i32, row_length: usize) -> Option<Vec<u8>> {
        let start = row.checked_mul(self.stride)?.checked_add(self.offset)?;
        let mut bytes = vec![0; row_length];
        self.file
            .read_exact_at(&mut bytes, u64::try_from(start).ok()?)
            .ok()?;
        Some(bytes)
    }
}

impl Dispatch<WlBuffer, BufferData> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &WlBuffer,
        _request: Request,
        _data: &BufferData,
        _handle: &DisplayHandle,
        _data_initializer: &mut DataInit<'_, Self>,
    ) {
    }
}
