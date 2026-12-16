pub fn travel_share(travel_millimetres: f64, touchpad_millimetres: f64) -> f64 {
    if touchpad_millimetres > 0.0 {
        travel_millimetres / touchpad_millimetres
    } else {
        0.0
    }
}
