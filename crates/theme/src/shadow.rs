#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    offset: (i32, i32),
    strength: (u32, f32),
}

impl Shadow {
    pub(crate) const fn new(offset: (i32, i32), strength: (u32, f32)) -> Self {
        Self { offset, strength }
    }

    pub const fn offset(&self) -> (i32, i32) {
        self.offset
    }

    pub const fn blur_radius(&self) -> u32 {
        self.strength.0
    }

    pub const fn opacity(&self) -> f32 {
        self.strength.1
    }
}
