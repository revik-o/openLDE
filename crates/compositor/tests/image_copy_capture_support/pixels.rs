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
