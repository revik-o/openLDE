#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colour {
    pub(crate) pixel: [u8; 4],
}

impl Colour {
    pub fn opaque(red: u8, green: u8, blue: u8) -> Self {
        Self {
            pixel: [blue, green, red, 255],
        }
    }
}
