use crate::Rectangle;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComparisonOutcome {
    Match,
    SizeMismatch {
        actual: (u32, u32),
        approved: (u32, u32),
    },
    Mismatch {
        differing_region: Rectangle,
        differing_pixels: usize,
    },
}
