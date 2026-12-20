pub const PADDING_SENTINEL: u8 = 0xA5;
const BYTES_PER_PIXEL: usize = 4;

pub fn captured_rgb(bytes: &[u8], (width, x, y): (u32, u32, u32)) -> Option<[u8; 3]> {
    let start = usize::try_from(y * width + x).ok()? * 4;
    let word = bytes.get(start..start + 4)?;
    let [blue, green, red] = *word.first_chunk::<3>()?;
    Some([red, green, blue])
}

pub fn count_rgb(bytes: &[u8], wanted: [u8; 3]) -> usize {
    let (words, _) = bytes.as_chunks::<4>();
    words
        .iter()
        .filter(|[blue, green, red, _]| [*red, *green, *blue] == wanted)
        .count()
}

fn rows_of(bytes: &[u8], (width, padding): (u32, u32)) -> impl Iterator<Item = (&[u8], &[u8])> {
    let row_bytes = usize::try_from(width).unwrap_or_default() * BYTES_PER_PIXEL;
    let padding = usize::try_from(padding).unwrap_or_default();
    bytes
        .chunks_exact((row_bytes + padding).max(1))
        .map(move |row| row.split_at(row_bytes))
}

pub fn count_rgb_in_area(
    bytes: &[u8],
    (width, left, top): (u32, u32, u32),
    (edge, wanted): (u32, [u8; 3]),
) -> usize {
    (top..top + edge)
        .flat_map(|y| (left..left + edge).map(move |x| (x, y)))
        .filter(|&(x, y)| captured_rgb(bytes, (width, x, y)) == Some(wanted))
        .count()
}

pub fn rgb([red, green, blue, _]: [u8; 4]) -> [u8; 3] {
    [red, green, blue]
}

pub fn pixel_bytes(bytes: &[u8], row: (u32, u32)) -> Vec<u8> {
    rows_of(bytes, row)
        .flat_map(|(pixels, _)| pixels.iter().copied())
        .collect()
}

pub fn padding_bytes(bytes: &[u8], row: (u32, u32)) -> Vec<u8> {
    rows_of(bytes, row)
        .flat_map(|(_, padding)| padding.iter().copied())
        .collect()
}
