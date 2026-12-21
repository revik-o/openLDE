use wayland_client::protocol::wl_shm::Format;

pub(crate) fn rgba_from_shared_memory(bytes: &[u8], format: Format) -> Vec<u8> {
    let (pixels, _) = bytes.as_chunks::<4>();
    pixels
        .iter()
        .copied()
        .flat_map(|[blue, green, red, alpha]| {
            let alpha = if format == Format::Xrgb8888 {
                u8::MAX
            } else {
                alpha
            };
            [red, green, blue, alpha]
        })
        .collect()
}
