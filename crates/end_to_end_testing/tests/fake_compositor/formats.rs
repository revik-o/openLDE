use std::fs::File;
use std::sync::Arc;

use wayland_server::protocol::wl_shm::{Format, Request as SharedMemoryRequest, WlShm};
use wayland_server::protocol::wl_shm_pool::{Request as PoolRequest, WlShmPool};
use wayland_server::{Client, DataInit, Dispatch, DisplayHandle};

use super::ServerState;
use super::announce::Announce;
use super::buffer_data::BufferData;

#[derive(Clone)]
pub struct Formats;

impl Announce<WlShm> for Formats {
    fn announce(shared_memory: &WlShm) {
        shared_memory.format(Format::Argb8888);
        shared_memory.format(Format::Xrgb8888);
    }
}

impl Dispatch<WlShm, Formats> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &WlShm,
        request: SharedMemoryRequest,
        _data: &Formats,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let SharedMemoryRequest::CreatePool {
            id, fd: descriptor, ..
        } = request
        {
            data_initializer.init(id, Arc::new(File::from(descriptor)));
        }
    }
}

impl Dispatch<WlShmPool, Arc<File>> for ServerState {
    fn request(
        _state: &mut Self,
        _client: &Client,
        _resource: &WlShmPool,
        request: PoolRequest,
        file: &Arc<File>,
        _handle: &DisplayHandle,
        data_initializer: &mut DataInit<'_, Self>,
    ) {
        if let PoolRequest::CreateBuffer {
            id,
            offset,
            width,
            height,
            stride,
            format,
        } = request
        {
            let data = BufferData::builder()
                .file(Arc::clone(file))
                .offset(offset)
                .size((width, height))
                .stride(stride)
                .format(format)
                .build();
            data_initializer.init(id, data);
        }
    }
}
