use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::thread::sleep;
use std::time::{Duration, Instant};

use evdev::InputEvent;
use evdev::uinput::VirtualDevice;

use crate::input_events::is_report;
use crate::input_script::InputScript;
use crate::step::Step;
use crate::timed_input_event::TimedInputEvent;
use crate::touchpad_device::create_touchpad;
use crate::virtual_keyboard::create_keyboard;

pub(crate) struct VirtualInputDevices {
    keyboard: VirtualDevice,
    touchpad: VirtualDevice,
}

fn emit_frame(
    device: &mut VirtualDevice,
    frame: &[TimedInputEvent],
    start: Instant,
) -> InputOutputResult<()> {
    let offset = frame.first().map_or(0, |event| event.offset_microseconds);
    let deadline = start + Duration::from_micros(offset);
    sleep(deadline.saturating_duration_since(Instant::now()));
    let events: Vec<InputEvent> = frame
        .iter()
        .filter(|event| !is_report(event))
        .map(|event| InputEvent::new(event.event_type, event.code, event.value))
        .collect();
    device.emit(&events)
}

fn play(device: &mut VirtualDevice, script: &InputScript) -> InputOutputResult<()> {
    let start = Instant::now();
    script
        .events
        .split_inclusive(is_report)
        .try_for_each(|frame| emit_frame(device, frame, start))
}

impl VirtualInputDevices {
    pub(crate) fn create() -> InputOutputResult<Self> {
        Ok(Self {
            keyboard: create_keyboard()?,
            touchpad: create_touchpad()?,
        })
    }

    pub(crate) fn perform(&mut self, step: &Step) -> InputOutputResult<()> {
        let script = InputScript::from_step(step)
            .map_err(|error| InputOutputError::other(error.to_string()))?;
        match step {
            Step::TouchpadSwipe { .. } => play(&mut self.touchpad, &script),
            _ => play(&mut self.keyboard, &script),
        }
    }
}
