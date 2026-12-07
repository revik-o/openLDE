use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::Shape;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorShape {
    Default,
    Text,
}

impl CursorShape {
    pub(crate) fn on_wire(self) -> Shape {
        match self {
            Self::Default => Shape::Default,
            Self::Text => Shape::Text,
        }
    }
}
