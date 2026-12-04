#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour {
    channels: [u8; 4],
}

impl Colour {
    pub const fn from_rgba(channels: [u8; 4]) -> Self {
        Self { channels }
    }

    pub const fn red(&self) -> u8 {
        let [red, _, _, _] = self.channels;
        red
    }

    pub const fn green(&self) -> u8 {
        let [_, green, _, _] = self.channels;
        green
    }

    pub const fn blue(&self) -> u8 {
        let [_, _, blue, _] = self.channels;
        blue
    }

    pub const fn alpha(&self) -> u8 {
        let [_, _, _, alpha] = self.channels;
        alpha
    }
}
