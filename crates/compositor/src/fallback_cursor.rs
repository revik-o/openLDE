use std::iter::repeat;

use xcursor::parser::Image;

const NOMINAL_SIZE: u32 = 24;
const OUTLINE: [u8; 4] = [0, 0, 0, 255];
const FILL: [u8; 4] = [255, 255, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];
const ARROW_ROWS: [&str; 19] = [
    "X",
    "XX",
    "X.X",
    "X..X",
    "X...X",
    "X....X",
    "X.....X",
    "X......X",
    "X.......X",
    "X........X",
    "X.....XXXXX",
    "X..X..X",
    "X.X X..X",
    "XX  X..X",
    "X    X..X",
    "     X..X",
    "      X..X",
    "      X..X",
    "       XX",
];

fn pixel(mark: char) -> [u8; 4] {
    match mark {
        'X' => OUTLINE,
        '.' => FILL,
        _ => CLEAR,
    }
}

pub(crate) fn fallback_image() -> Image {
    let width = ARROW_ROWS
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or_default();
    let pixels_rgba = ARROW_ROWS
        .iter()
        .flat_map(|row| row.chars().chain(repeat(' ')).take(width))
        .flat_map(pixel)
        .collect();
    Image {
        size: NOMINAL_SIZE,
        width: u32::try_from(width).unwrap_or_default(),
        height: u32::try_from(ARROW_ROWS.len()).unwrap_or_default(),
        xhot: 0,
        yhot: 0,
        delay: 0,
        pixels_rgba,
        pixels_argb: Vec::new(),
    }
}
