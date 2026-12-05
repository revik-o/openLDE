use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rectangle {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub(crate) fn include(&mut self, (horizontal, vertical): (u32, u32)) {
        let right = (self.x + self.width).max(horizontal + 1);
        let bottom = (self.y + self.height).max(vertical + 1);
        self.x = self.x.min(horizontal);
        self.y = self.y.min(vertical);
        self.width = right - self.x;
        self.height = bottom - self.y;
    }
}
