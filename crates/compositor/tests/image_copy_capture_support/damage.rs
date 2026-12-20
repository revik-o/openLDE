pub type DamageRegion = (i32, i32, i32, i32);

pub fn damage_covers(regions: &[DamageRegion], (x, y): (u32, u32)) -> bool {
    let (x, y) = (i64::from(x), i64::from(y));
    regions.iter().any(|&(left, top, width, height)| {
        let (left, top) = (i64::from(left), i64::from(top));
        (left..left + i64::from(width)).contains(&x) && (top..top + i64::from(height)).contains(&y)
    })
}

pub fn damaged_area(regions: &[DamageRegion]) -> i64 {
    regions
        .iter()
        .map(|&(_, _, width, height)| i64::from(width) * i64::from(height))
        .sum()
}
