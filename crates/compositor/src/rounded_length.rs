use smithay::utils::{Logical, Point};

pub(crate) fn rounded(amount: f64) -> i32 {
    Point::<f64, Logical>::from((amount, 0.0))
        .to_i32_round::<i32>()
        .x
}
