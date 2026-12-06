use wayland_protocols::xdg::shell::client::xdg_positioner::Anchor as WireAnchor;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Anchor {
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

impl Anchor {
    pub(crate) fn to_wire(self) -> WireAnchor {
        match self {
            Self::None => WireAnchor::None,
            Self::Top => WireAnchor::Top,
            Self::Bottom => WireAnchor::Bottom,
            Self::Left => WireAnchor::Left,
            Self::Right => WireAnchor::Right,
            Self::TopLeft => WireAnchor::TopLeft,
            Self::BottomLeft => WireAnchor::BottomLeft,
            Self::TopRight => WireAnchor::TopRight,
            Self::BottomRight => WireAnchor::BottomRight,
        }
    }
}
