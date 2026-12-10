use crate::ShellImage;

pub struct PaintedImage {
    image: ShellImage,
    insets: (u32, u32, u32, u32),
}

impl PaintedImage {
    pub(crate) fn new(image: ShellImage, insets: (u32, u32, u32, u32)) -> Self {
        Self { image, insets }
    }

    pub fn image(&self) -> &ShellImage {
        &self.image
    }

    pub fn insets(&self) -> (u32, u32, u32, u32) {
        self.insets
    }
}
