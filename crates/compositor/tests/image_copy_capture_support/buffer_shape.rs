use bon::Builder;
use wayland_client::protocol::wl_shm::Format;

#[derive(Builder, Clone, Copy, Debug)]
pub struct BufferShape {
    pub width: u32,
    pub height: u32,
    pub format: Format,
}

impl BufferShape {
    pub fn without_last_row(self) -> Self {
        Self::builder()
            .width(self.width)
            .height(self.height.saturating_sub(1))
            .format(self.format)
            .build()
    }

    pub fn one_row_and_column_larger(self) -> Self {
        Self::builder()
            .width(self.width + 1)
            .height(self.height + 1)
            .format(self.format)
            .build()
    }
}
