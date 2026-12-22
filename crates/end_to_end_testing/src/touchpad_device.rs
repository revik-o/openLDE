use std::io::Result as InputOutputResult;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{AbsInfo, AbsoluteAxisCode, AttributeSet, KeyCode, PropType, UinputAbsSetup};

use crate::virtual_touchpad::VIRTUAL_TOUCHPAD;

const TRACKING_IDENTIFIER_LIMIT: i32 = 65535;

fn axis(code: AbsoluteAxisCode, maximum: i32, resolution: i32) -> UinputAbsSetup {
    UinputAbsSetup::new(code, AbsInfo::new(0, 0, maximum, 0, 0, resolution))
}

fn axes() -> Vec<UinputAbsSetup> {
    let resolution = VIRTUAL_TOUCHPAD.units_per_millimetre;
    let maximum_x = VIRTUAL_TOUCHPAD.maximum_x();
    let maximum_y = VIRTUAL_TOUCHPAD.maximum_y();
    vec![
        axis(AbsoluteAxisCode::ABS_X, maximum_x, resolution),
        axis(AbsoluteAxisCode::ABS_Y, maximum_y, resolution),
        axis(AbsoluteAxisCode::ABS_MT_POSITION_X, maximum_x, resolution),
        axis(AbsoluteAxisCode::ABS_MT_POSITION_Y, maximum_y, resolution),
        axis(
            AbsoluteAxisCode::ABS_MT_SLOT,
            i32::from(VIRTUAL_TOUCHPAD.slot_count) - 1,
            0,
        ),
        axis(
            AbsoluteAxisCode::ABS_MT_TRACKING_ID,
            TRACKING_IDENTIFIER_LIMIT,
            0,
        ),
    ]
}

fn with_axes(builder: VirtualDeviceBuilder) -> InputOutputResult<VirtualDeviceBuilder> {
    axes()
        .iter()
        .try_fold(builder, VirtualDeviceBuilder::with_absolute_axis)
}

pub(crate) fn create_touchpad() -> InputOutputResult<VirtualDevice> {
    let buttons = AttributeSet::from_iter([
        KeyCode::BTN_LEFT,
        KeyCode::BTN_TOUCH,
        KeyCode::BTN_TOOL_FINGER,
        KeyCode::BTN_TOOL_DOUBLETAP,
        KeyCode::BTN_TOOL_TRIPLETAP,
        KeyCode::BTN_TOOL_QUADTAP,
        KeyCode::BTN_TOOL_QUINTTAP,
    ]);
    let properties = AttributeSet::from_iter([PropType::POINTER, PropType::BUTTONPAD]);
    with_axes(
        VirtualDevice::builder()?
            .name(VIRTUAL_TOUCHPAD.name)
            .with_keys(&buttons)?
            .with_properties(&properties)?,
    )?
    .build()
}
