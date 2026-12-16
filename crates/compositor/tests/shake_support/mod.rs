use std::time::Duration;

use bon::Builder;
use openlde_compositor::{CompositorError, RunningCompositor};

use crate::cursor_support::CURSOR_EDGE;

pub const ENLARGED_EDGE: u32 = CURSOR_EDGE * 4;
pub const EDGE_TOLERANCE: u32 = 2;
pub const SHAKE_STROKES: u32 = 80;
pub const SETTLE_TIME: Duration = Duration::from_secs(1);
pub const SHAKE_START: Duration = Duration::from_millis(100);

const STROKE_DISTANCE: f64 = 40.0;
const STEPS_PER_STROKE: u32 = 4;
const STEP_INTERVAL: Duration = Duration::from_millis(4);

#[derive(Builder)]
pub struct Shake {
    start: (f64, f64),
    begin: Duration,
    strokes: u32,
}

pub fn shake_pointer(
    running: &RunningCompositor,
    shake: &Shake,
) -> Result<Duration, CompositorError> {
    let steps = shake.strokes * STEPS_PER_STROKE;
    (1..=steps).try_for_each(|step| {
        let stroke = (step - 1) / STEPS_PER_STROKE;
        let within = f64::from(step - stroke * STEPS_PER_STROKE);
        let travelled = STROKE_DISTANCE * within / f64::from(STEPS_PER_STROKE);
        let offset = if stroke.is_multiple_of(2) {
            travelled
        } else {
            STROKE_DISTANCE - travelled
        };
        running.move_pointer_to_at(
            (shake.start.0 + offset, shake.start.1),
            shake.begin + STEP_INTERVAL * step,
        )
    })?;
    Ok(shake.begin + STEP_INTERVAL * steps)
}

pub fn pixel_at_pointer(
    running: &RunningCompositor,
    (pointer, time): ((u32, u32), Duration),
) -> Result<Option<[u8; 4]>, CompositorError> {
    Ok(running
        .render_frame_at(time)?
        .pixel_at(pointer.0, pointer.1))
}
