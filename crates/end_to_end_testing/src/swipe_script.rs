use bon::Builder;
use evdev::{AbsoluteAxisCode, KeyCode};
use num_traits::ToPrimitive;

use crate::input_events::{RawEvent, absolute_event, frame, key_event};
use crate::input_script_error::InputScriptError;
use crate::timed_input_event::TimedInputEvent;
use crate::virtual_touchpad::VIRTUAL_TOUCHPAD;

const FRAME_INTERVAL_MICROSECONDS: u64 = 10_000;
const FIRST_TRACKING_IDENTIFIER: i32 = 100;
const FINGER_SPACING_MILLIMETRES: i32 = 15;
const NORMALISED_UNITS_PER_INCH: f64 = 1000.0;
const MILLIMETRES_PER_INCH: f64 = 25.4;
const TOOL_BUTTONS: [KeyCode; 5] = [
    KeyCode::BTN_TOOL_FINGER,
    KeyCode::BTN_TOOL_DOUBLETAP,
    KeyCode::BTN_TOOL_TRIPLETAP,
    KeyCode::BTN_TOOL_QUADTAP,
    KeyCode::BTN_TOOL_QUINTTAP,
];

#[derive(Builder)]
pub(crate) struct SwipePlan {
    fingers: u8,
    delta_x: f64,
    delta_y: f64,
    duration_microseconds: u64,
    release: bool,
}

fn touchpad_units(normalised: f64) -> Option<i32> {
    let millimetres = normalised / NORMALISED_UNITS_PER_INCH * MILLIMETRES_PER_INCH;
    (millimetres * f64::from(VIRTUAL_TOUCHPAD.units_per_millimetre))
        .round()
        .to_i32()
}

fn cumulative_shifts(total: i32, frame_count: u64) -> Vec<i32> {
    (0..frame_count)
        .scan(0_i32, |moved, frame_index| {
            let frames_left = i32::try_from(frame_count - frame_index).unwrap_or(1);
            *moved += (total - *moved) / frames_left;
            Some(*moved)
        })
        .collect()
}

impl SwipePlan {
    pub(crate) fn events(&self) -> Result<Vec<TimedInputEvent>, InputScriptError> {
        let tool = self.tool_button()?;
        let (shift_x, shift_y) = self.touchpad_shift()?;
        let frame_count = self
            .duration_microseconds
            .div_ceil(FRAME_INTERVAL_MICROSECONDS)
            .max(1);
        let paths = cumulative_shifts(shift_x, frame_count)
            .into_iter()
            .zip(cumulative_shifts(shift_y, frame_count));
        let landing = frame(0, self.landing_events(tool));
        let motion = paths.zip(1_u64..).flat_map(|(shift, index)| {
            let offset = (index * FRAME_INTERVAL_MICROSECONDS).min(self.duration_microseconds);
            frame(offset, self.finger_events(shift, false))
        });
        let lift = self.release.then(|| {
            frame(
                self.duration_microseconds + FRAME_INTERVAL_MICROSECONDS,
                self.lift_events(tool),
            )
        });
        Ok(landing
            .into_iter()
            .chain(motion)
            .chain(lift.into_iter().flatten())
            .collect())
    }

    fn tool_button(&self) -> Result<KeyCode, InputScriptError> {
        usize::from(self.fingers)
            .checked_sub(1)
            .and_then(|index| TOOL_BUTTONS.get(index))
            .copied()
            .ok_or(InputScriptError::UnsupportedFingerCount(self.fingers))
    }

    fn touchpad_shift(&self) -> Result<(i32, i32), InputScriptError> {
        touchpad_units(self.delta_x)
            .zip(touchpad_units(self.delta_y))
            .filter(|&shift| self.stays_on_touchpad(shift))
            .ok_or(InputScriptError::SwipeLeavesTouchpad {
                fingers: self.fingers,
                delta_x: self.delta_x,
                delta_y: self.delta_y,
            })
    }

    fn stays_on_touchpad(&self, shift: (i32, i32)) -> bool {
        let vertical_end = (VIRTUAL_TOUCHPAD.maximum_y() / 2).saturating_add(shift.1);
        (0..self.fingers)
            .flat_map(|finger| {
                [
                    self.start_x(finger),
                    self.start_x(finger).saturating_add(shift.0),
                ]
            })
            .all(|position| (0..=VIRTUAL_TOUCHPAD.maximum_x()).contains(&position))
            && (0..=VIRTUAL_TOUCHPAD.maximum_y()).contains(&vertical_end)
    }

    fn start_x(&self, finger: u8) -> i32 {
        let offset_steps = 2 * i32::from(finger) - (i32::from(self.fingers) - 1);
        VIRTUAL_TOUCHPAD.maximum_x() / 2
            + offset_steps * FINGER_SPACING_MILLIMETRES * VIRTUAL_TOUCHPAD.units_per_millimetre / 2
    }

    fn finger_events(&self, shift: (i32, i32), landing: bool) -> Vec<RawEvent> {
        (0..self.fingers)
            .flat_map(|finger| {
                let tracking = landing.then(|| {
                    absolute_event(
                        AbsoluteAxisCode::ABS_MT_TRACKING_ID,
                        FIRST_TRACKING_IDENTIFIER + i32::from(finger),
                    )
                });
                [
                    Some(absolute_event(
                        AbsoluteAxisCode::ABS_MT_SLOT,
                        i32::from(finger),
                    )),
                    tracking,
                    Some(absolute_event(
                        AbsoluteAxisCode::ABS_MT_POSITION_X,
                        self.start_x(finger) + shift.0,
                    )),
                    Some(absolute_event(
                        AbsoluteAxisCode::ABS_MT_POSITION_Y,
                        VIRTUAL_TOUCHPAD.maximum_y() / 2 + shift.1,
                    )),
                ]
            })
            .flatten()
            .collect()
    }

    fn landing_events(&self, tool: KeyCode) -> Vec<RawEvent> {
        self.finger_events((0, 0), true)
            .into_iter()
            .chain([key_event(KeyCode::BTN_TOUCH, 1), key_event(tool, 1)])
            .collect()
    }

    fn lift_events(&self, tool: KeyCode) -> Vec<RawEvent> {
        (0..self.fingers)
            .flat_map(|finger| {
                [
                    absolute_event(AbsoluteAxisCode::ABS_MT_SLOT, i32::from(finger)),
                    absolute_event(AbsoluteAxisCode::ABS_MT_TRACKING_ID, -1),
                ]
            })
            .chain([key_event(KeyCode::BTN_TOUCH, 0), key_event(tool, 0)])
            .collect()
    }
}
