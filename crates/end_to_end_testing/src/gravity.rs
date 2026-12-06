use wayland_protocols::xdg::shell::client::xdg_positioner::Gravity as WireGravity;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Gravity {
    #[default]
    None,
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    BottomLeft,
    TopRight,
    BottomRight,
}

impl Gravity {
    pub(crate) fn to_wire(self) -> WireGravity {
        WireGravity::try_from(self as u32).unwrap_or(WireGravity::None)
    }
}
