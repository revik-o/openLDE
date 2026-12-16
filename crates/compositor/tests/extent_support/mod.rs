use bon::Builder;
use openlde_compositor::CapturedFrame;

use crate::cursor_support::{OUTPUT_HEIGHT, OUTPUT_WIDTH};

#[derive(Builder, Debug)]
pub struct Extent {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

impl Extent {
    pub fn tip(&self) -> (u32, u32) {
        (self.left + self.width / 4, self.top + self.height / 4)
    }
}

pub fn extent_of(frame: &CapturedFrame, colour: [u8; 4]) -> Option<Extent> {
    let matching: Vec<(u32, u32)> = (0..OUTPUT_HEIGHT)
        .flat_map(|y| (0..OUTPUT_WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| frame.pixel_at(x, y) == Some(colour))
        .collect();
    let left = matching.iter().map(|&(x, _)| x).min()?;
    let right = matching.iter().map(|&(x, _)| x).max()?;
    let top = matching.iter().map(|&(_, y)| y).min()?;
    let bottom = matching.iter().map(|&(_, y)| y).max()?;
    Some(
        Extent::builder()
            .left(left)
            .top(top)
            .width(right - left + 1)
            .height(bottom - top + 1)
            .build(),
    )
}
