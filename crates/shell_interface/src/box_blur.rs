use std::iter::once;

pub(crate) fn box_blurred(pixels: Vec<u32>, side: usize, radius: usize) -> Vec<u32> {
    [radius, radius].into_iter().fold(pixels, |lines, pass| {
        blurred_rows_transposed(&lines, side, pass)
    })
}

fn blurred_rows_transposed(pixels: &[u32], side: usize, radius: usize) -> Vec<u32> {
    let rows: Vec<Vec<u32>> = pixels
        .chunks_exact(side.max(1))
        .map(|row| blurred_line(row, radius))
        .collect();
    (0..side)
        .flat_map(|column| rows.iter().filter_map(move |row| row.get(column).copied()))
        .collect()
}

fn blurred_line(line: &[u32], radius: usize) -> Vec<u32> {
    let running = line.iter().scan(0_u64, |total, &value| {
        *total += u64::from(value);
        Some(*total)
    });
    let totals: Vec<u64> = once(0).chain(running).collect();
    let width = u64::try_from(2 * radius + 1).unwrap_or(u64::MAX);
    let before = |end: usize| totals.get(end.min(line.len())).copied().unwrap_or_default();
    (0..line.len())
        .map(|index| {
            let sum = before(index + radius + 1) - before(index.saturating_sub(radius));
            u32::try_from((sum + width / 2) / width).unwrap_or(u32::MAX)
        })
        .collect()
}
