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

    #[must_use]
    pub fn with_alpha(self, alpha: u8) -> Self {
        let premultiplied =
            |channel: u8| ((u16::from(channel) * u16::from(alpha) + 127) / 255).to_le_bytes()[0];
        let [blue, green, red, _] = self.pixel;
        Self {
            pixel: [
                premultiplied(blue),
                premultiplied(green),
                premultiplied(red),
                alpha,
            ],
        }
    }
}
