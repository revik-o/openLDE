use bon::Builder;

use crate::flag::Flag;

#[derive(Builder, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeviceCapabilities {
    #[builder(with = |supported: bool| Flag::from(supported), default)]
    keyboard: Flag,
    #[builder(with = |supported: bool| Flag::from(supported), default)]
    pointer: Flag,
    #[builder(with = |supported: bool| Flag::from(supported), default)]
    touch: Flag,
    #[builder(with = |supported: bool| Flag::from(supported), default)]
    gesture: Flag,
    #[builder(default)]
    tap_finger_count: u32,
}

impl DeviceCapabilities {
    pub fn keyboard(&self) -> bool {
        self.keyboard.is_enabled()
    }

    pub fn pointer(&self) -> bool {
        self.pointer.is_enabled()
    }

    pub fn touch(&self) -> bool {
        self.touch.is_enabled()
    }

    pub fn gesture(&self) -> bool {
        self.gesture.is_enabled()
    }

    pub fn tap_finger_count(&self) -> u32 {
        self.tap_finger_count
    }
}
