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
        let premultiplied = |channel: u8| {
            let scaled = (u16::from(channel) * u16::from(alpha) + 127) / 255;
            u8::try_from(scaled).unwrap_or(u8::MAX)
        };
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
