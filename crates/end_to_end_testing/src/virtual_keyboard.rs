use std::io::Result as InputOutputResult;

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, KeyCode};

const KEYBOARD_NAME: &str = "openlde virtual keyboard";
const FIRST_KEY: u16 = 1;
pub(crate) const LAST_KEY: u16 = 248;

pub(crate) fn create_keyboard() -> InputOutputResult<VirtualDevice> {
    let keys: AttributeSet<KeyCode> = (FIRST_KEY..=LAST_KEY).map(KeyCode).collect();
    VirtualDevice::builder()?
        .name(KEYBOARD_NAME)
        .with_keys(&keys)?
        .build()
}
