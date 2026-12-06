#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerEvent {
    Enter { x: f64, y: f64 },
    Leave,
    Motion { x: f64, y: f64 },
    Button { button: u32, pressed: bool },
    Axis { horizontal: f64, vertical: f64 },
}
