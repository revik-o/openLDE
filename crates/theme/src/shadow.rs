#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    offset: (i32, i32),
    spread: ShadowSpread,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShadowSpread {
    pub(crate) blur_radius: u32,
    pub(crate) opacity: f32,
}

impl Shadow {
    pub(crate) const fn new(offset: (i32, i32), spread: ShadowSpread) -> Self {
        Self { offset, spread }
    }

    pub const fn offset(&self) -> (i32, i32) {
        self.offset
    }

    pub const fn blur_radius(&self) -> u32 {
        self.spread.blur_radius
    }

    pub const fn opacity(&self) -> f32 {
        self.spread.opacity
    }
}
