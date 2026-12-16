const KNEE: f64 = 0.10;
const SOFT_RANGE: f64 = 0.15;
const LIMIT: f64 = 0.25;

pub(crate) fn banded(position: f64, (lower, upper): (f64, f64)) -> f64 {
    if position > upper {
        upper + stretch(position - upper)
    } else if position < lower {
        lower - stretch(lower - position)
    } else {
        position
    }
}

pub(crate) fn banded_slope(position: f64, (lower, upper): (f64, f64)) -> f64 {
    let overshoot = (position - upper).max(lower - position).max(0.0);
    if overshoot <= KNEE {
        1.0
    } else {
        let squeeze = ((overshoot - KNEE) / SOFT_RANGE).tanh();
        1.0 - squeeze * squeeze
    }
}

fn stretch(overshoot: f64) -> f64 {
    if overshoot <= KNEE {
        overshoot
    } else {
        (KNEE + SOFT_RANGE * ((overshoot - KNEE) / SOFT_RANGE).tanh()).min(LIMIT)
    }
}
