use bon::Builder;

use crate::DeviceKind;

#[derive(Builder, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeviceSettings {
    #[builder(default)]
    tap_to_click: bool,
    #[builder(default)]
    natural_scrolling: bool,
    #[builder(default)]
    disable_while_typing: bool,
}

impl DeviceSettings {
    pub fn for_kind(kind: DeviceKind) -> DeviceSettings {
        let touchpad = kind == DeviceKind::Touchpad;
        DeviceSettings::builder()
            .tap_to_click(touchpad)
            .natural_scrolling(touchpad)
            .disable_while_typing(touchpad)
            .build()
    }

    pub fn tap_to_click(&self) -> bool {
        self.tap_to_click
    }

    pub fn natural_scrolling(&self) -> bool {
        self.natural_scrolling
    }

    pub fn disable_while_typing(&self) -> bool {
        self.disable_while_typing
    }
}
