use crate::touchpad_description::TouchpadDescription;

pub const VIRTUAL_TOUCHPAD: TouchpadDescription = TouchpadDescription {
    name: "openlde virtual touchpad",
    width_millimetres: 100,
    height_millimetres: 70,
    units_per_millimetre: 40,
    slot_count: 5,
};
