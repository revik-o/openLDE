use crate::DeviceCapabilities;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Touchpad,
    Touchscreen,
    Other,
}

impl DeviceKind {
    pub fn classify(capabilities: DeviceCapabilities) -> DeviceKind {
        if capabilities.pointer() {
            let has_touchpad_features =
                capabilities.gesture() || capabilities.tap_finger_count() > 0;
            if has_touchpad_features {
                DeviceKind::Touchpad
            } else {
                DeviceKind::Mouse
            }
        } else if capabilities.touch() {
            DeviceKind::Touchscreen
        } else if capabilities.keyboard() {
            DeviceKind::Keyboard
        } else {
            DeviceKind::Other
        }
    }
}
