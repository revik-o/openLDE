use openlde_input::{DeviceCapabilities, DeviceKind, DeviceSettings};

#[test]
fn touchpad_is_classified_by_its_capabilities() {
    let touchpad = DeviceCapabilities::builder()
        .pointer(true)
        .gesture(true)
        .tap_finger_count(3)
        .build();
    let mouse = DeviceCapabilities::builder().pointer(true).build();
    let keyboard = DeviceCapabilities::builder().keyboard(true).build();
    let touchscreen = DeviceCapabilities::builder().touch(true).build();

    assert_eq!(DeviceKind::classify(touchpad), DeviceKind::Touchpad);
    assert_eq!(DeviceKind::classify(mouse), DeviceKind::Mouse);
    assert_eq!(DeviceKind::classify(keyboard), DeviceKind::Keyboard);
    assert_eq!(DeviceKind::classify(touchscreen), DeviceKind::Touchscreen);
}

#[test]
fn touchpad_settings_enable_tap_to_click() {
    let touchpad = DeviceSettings::for_kind(DeviceKind::Touchpad);
    let mouse = DeviceSettings::for_kind(DeviceKind::Mouse);

    assert!(touchpad.tap_to_click());
    assert!(touchpad.natural_scrolling());
    assert!(touchpad.disable_while_typing());
    assert!(!mouse.tap_to_click());
    assert!(!mouse.natural_scrolling());
    assert!(!mouse.disable_while_typing());
}
