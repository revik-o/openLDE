use wayland_protocols::xdg::shell::client::xdg_positioner::ConstraintAdjustment as WireAdjustment;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ConstraintAdjustment {
    #[default]
    None,
    SlideX,
    SlideY,
    FlipX,
    FlipY,
    ResizeX,
    ResizeY,
}

impl ConstraintAdjustment {
    pub(crate) fn to_wire(self) -> WireAdjustment {
        match self {
            Self::None => WireAdjustment::None,
            Self::SlideX => WireAdjustment::SlideX,
            Self::SlideY => WireAdjustment::SlideY,
            Self::FlipX => WireAdjustment::FlipX,
            Self::FlipY => WireAdjustment::FlipY,
            Self::ResizeX => WireAdjustment::ResizeX,
            Self::ResizeY => WireAdjustment::ResizeY,
        }
    }
}
