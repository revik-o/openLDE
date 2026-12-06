use bon::Builder;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Support {
    #[default]
    Absent,
    Present,
}

impl From<bool> for Support {
    fn from(supported: bool) -> Self {
        if supported {
            Support::Present
        } else {
            Support::Absent
        }
    }
}

impl Support {
    fn is_present(self) -> bool {
        self == Support::Present
    }
}

#[derive(Builder, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeviceCapabilities {
    #[builder(with = |supported: bool| Support::from(supported), default)]
    keyboard: Support,
    #[builder(with = |supported: bool| Support::from(supported), default)]
    pointer: Support,
    #[builder(with = |supported: bool| Support::from(supported), default)]
    touch: Support,
    #[builder(with = |supported: bool| Support::from(supported), default)]
    gesture: Support,
    #[builder(default)]
    tap_finger_count: u32,
}

impl DeviceCapabilities {
    pub fn keyboard(&self) -> bool {
        self.keyboard.is_present()
    }

    pub fn pointer(&self) -> bool {
        self.pointer.is_present()
    }

    pub fn touch(&self) -> bool {
        self.touch.is_present()
    }

    pub fn gesture(&self) -> bool {
        self.gesture.is_present()
    }

    pub fn tap_finger_count(&self) -> u32 {
        self.tap_finger_count
    }
}
