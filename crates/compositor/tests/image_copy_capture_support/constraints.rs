use wayland_client::protocol::wl_shm::Format;

use super::BufferShape;

#[derive(Clone, Debug, Default)]
pub struct Constraints {
    pub size: Option<(u32, u32)>,
    pub formats: Vec<Format>,
}

impl Constraints {
    pub fn preferred_format(&self) -> Option<Format> {
        self.formats
            .iter()
            .copied()
            .find(|format| matches!(format, Format::Argb8888 | Format::Xrgb8888))
    }

    pub fn full_shape(&self) -> Option<BufferShape> {
        let (width, height) = self.size?;
        Some(
            BufferShape::builder()
                .width(width)
                .height(height)
                .format(self.preferred_format()?)
                .build(),
        )
    }
}
