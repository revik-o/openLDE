use wayland_protocols::xdg::shell::client::xdg_toplevel::ResizeEdge as WireResizeEdge;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResizeEdge {
    Top = 1,
    Bottom = 2,
    Left = 4,
    TopLeft = 5,
    BottomLeft = 6,
    Right = 8,
    TopRight = 9,
    BottomRight = 10,
}

impl ResizeEdge {
    pub(crate) fn to_wire(self) -> WireResizeEdge {
        WireResizeEdge::try_from(self as u32).unwrap_or(WireResizeEdge::None)
    }
}
