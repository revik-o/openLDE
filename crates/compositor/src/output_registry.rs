use std::collections::HashMap;

use openlde_window_management::{OutputIdentifier, OutputLayout, OutputRecord, Rectangle};
use smithay::output::{Mode, Output, PhysicalProperties, Scale, Subpixel};
use smithay::reexports::wayland_server::DisplayHandle;
use smithay::reexports::wayland_server::backend::GlobalId;
use smithay::utils::{Logical, Point, Transform};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::frame_bounds::union;
use crate::window_registry::{HeldWindows, WindowRegistry};

const MAXIMUM_STRING_BYTES: usize = 4083;

#[derive(Default)]
pub(crate) struct OutputRegistry {
    layout: OutputLayout,
    outputs: HashMap<Output, OutputIdentifier>,
}

impl OutputRegistry {
    pub(crate) fn connect(
        &mut self,
        display: &DisplayHandle,
        record: OutputRecord,
    ) -> Result<(), CompositorError> {
        let identifier = record.identifier;
        if self.layout.logical_geometry(identifier).is_some() || !self.accepts_name(&record.name) {
            return Err(CompositorError::Unavailable);
        }
        let mode = mode_of(&record)?;
        let scale = scale_of(&record)?;
        let output = unplaced_output(record.name.clone());
        if output.description().len() > MAXIMUM_STRING_BYTES {
            return Err(CompositorError::Unavailable);
        }
        self.layout.connect(record);
        let geometry = self
            .layout
            .logical_geometry(identifier)
            .ok_or(CompositorError::Unavailable)?;
        announce(&output, (mode, scale), geometry);
        let global = output.create_global::<HeadlessState>(display);
        output.user_data().insert_if_missing_threadsafe(|| global);
        self.outputs.insert(output, identifier);
        Ok(())
    }

    pub(crate) fn disconnect(
        &mut self,
        display: &DisplayHandle,
        identifier: OutputIdentifier,
    ) -> Result<(Output, GlobalId), CompositorError> {
        let output = self
            .output_of(identifier)
            .cloned()
            .ok_or(CompositorError::Unavailable)?;
        let global = output
            .user_data()
            .get::<GlobalId>()
            .cloned()
            .ok_or(CompositorError::Unavailable)?;
        output.leave_all();
        self.outputs.remove(&output);
        self.layout.disconnect(identifier);
        display.disable_global::<HeadlessState>(global.clone());
        self.reposition();
        Ok((output, global))
    }

    fn reposition(&self) {
        self.placed()
            .filter(|(output, area)| output.current_location() != (area.x, area.y).into())
            .for_each(|(output, area)| {
                output.change_current_state(None, None, None, Some((area.x, area.y).into()));
            });
    }

    pub(crate) fn windows_by_output(&self, windows: &WindowRegistry) -> Vec<HeldWindows> {
        self.areas()
            .into_iter()
            .map(|(identifier, area)| {
                let held = windows.windows_held_by(identifier, |frame| self.output_holding(frame));
                (identifier, area, held)
            })
            .collect()
    }

    pub(crate) fn areas(&self) -> Vec<(OutputIdentifier, Rectangle)> {
        self.outputs
            .values()
            .filter_map(|identifier| {
                Some((*identifier, self.layout.logical_geometry(*identifier)?))
            })
            .collect()
    }

    pub(crate) fn output_holding(&self, frame: Rectangle) -> Option<OutputIdentifier> {
        let middle = |start: i32, length: i32| f64::from(start) + f64::from(length) / 2.0;
        self.layout
            .output_at(middle(frame.x, frame.width), middle(frame.y, frame.height))
            .or_else(|| self.primary_identifier())
    }

    pub(crate) fn usable_area_of(&self, identifier: OutputIdentifier) -> Option<Rectangle> {
        self.layout.usable_area(identifier)
    }

    pub(crate) fn usable_area_holding(&self, frame: Rectangle) -> Option<Rectangle> {
        self.output_holding(frame)
            .and_then(|identifier| self.usable_area_of(identifier))
    }

    pub(crate) fn reconfigure(&mut self, record: OutputRecord) -> Result<(), CompositorError> {
        let identifier = record.identifier;
        let output = self
            .output_of(identifier)
            .cloned()
            .ok_or(CompositorError::Unavailable)?;
        let record = placeable(record)?;
        let (mode, scale) = (mode_of(&record)?, scale_of(&record)?);
        self.layout.connect(record);
        let geometry = self
            .layout
            .logical_geometry(identifier)
            .ok_or(CompositorError::Unavailable)?;
        let previous = output.current_mode();
        announce(&output, (mode, scale), geometry);
        self.reposition();
        previous
            .filter(|previous| *previous != mode)
            .into_iter()
            .for_each(|previous| output.delete_mode(previous));
        Ok(())
    }

    pub(crate) fn primary_record(&self) -> Option<OutputRecord> {
        let identifier = self.primary_identifier()?;
        let output = self.output_of(identifier)?;
        let mode = output.current_mode()?;
        let record = OutputRecord::builder()
            .identifier(identifier)
            .name(output.name())
            .pixel_width(u32::try_from(mode.size.w).ok()?)
            .pixel_height(u32::try_from(mode.size.h).ok()?)
            .refresh_millihertz(u32::try_from(mode.refresh).ok()?)
            .scale(output.current_scale().fractional_scale());
        Some(record.build())
    }

    pub(crate) fn placed(&self) -> impl Iterator<Item = (&Output, Rectangle)> {
        self.outputs.iter().filter_map(|(output, identifier)| {
            let area = self.layout.logical_geometry(*identifier)?;
            Some((output, area))
        })
    }

    pub(crate) fn primary_area(
        &self,
        area_of: fn(&OutputLayout, OutputIdentifier) -> Option<Rectangle>,
    ) -> Option<Rectangle> {
        self.layout
            .output_at(0.0, 0.0)
            .and_then(|identifier| area_of(&self.layout, identifier))
    }

    pub(crate) fn primary_identifier(&self) -> Option<OutputIdentifier> {
        self.layout.output_at(0.0, 0.0)
    }

    pub(crate) fn primary_output(&self) -> Option<&Output> {
        self.output_of(self.primary_identifier()?)
    }

    pub(crate) fn logical_area(&self, identifier: OutputIdentifier) -> Option<Rectangle> {
        self.layout.logical_geometry(identifier)
    }

    pub(crate) fn logical_origin(&self, identifier: OutputIdentifier) -> Option<(i32, i32)> {
        self.layout
            .logical_geometry(identifier)
            .map(|geometry| (geometry.x, geometry.y))
    }

    pub(crate) fn scale_at(&self, x: f64, y: f64) -> Option<f64> {
        self.output_of(self.layout.output_at(x, y)?)
            .map(|output| output.current_scale().fractional_scale())
    }

    pub(crate) fn clamp(&self, location: Point<f64, Logical>) -> Option<Point<f64, Logical>> {
        self.outputs
            .values()
            .filter_map(|identifier| self.layout.logical_geometry(*identifier))
            .map(|geometry| clamped_into(geometry, location))
            .min_by(|first, second| {
                distance(*first, location).total_cmp(&distance(*second, location))
            })
    }

    pub(crate) fn bounds(&self) -> Option<Rectangle> {
        self.outputs
            .values()
            .filter_map(|identifier| self.layout.logical_geometry(*identifier))
            .reduce(union)
    }

    pub(crate) fn identifier_of(&self, output: &Output) -> Option<OutputIdentifier> {
        self.outputs.get(output).copied()
    }

    pub(crate) fn output_of(&self, identifier: OutputIdentifier) -> Option<&Output> {
        self.outputs
            .iter()
            .find(|(_, candidate)| **candidate == identifier)
            .map(|(output, _)| output)
    }

    fn accepts_name(&self, name: &str) -> bool {
        is_protocol_name(name) && self.outputs.keys().all(|output| output.name() != name)
    }
}

fn is_protocol_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn clamped_into(geometry: Rectangle, location: Point<f64, Logical>) -> Point<f64, Logical> {
    let span = |start: i32, length: i32, value: f64| {
        let first = f64::from(start);
        let last = first + f64::from(length.max(1)) - 1.0;
        value.clamp(first, last)
    };
    Point::from((
        span(geometry.x, geometry.width, location.x),
        span(geometry.y, geometry.height, location.y),
    ))
}

fn distance(first: Point<f64, Logical>, second: Point<f64, Logical>) -> f64 {
    let offset = first - second;
    offset.x.hypot(offset.y)
}

fn placeable(record: OutputRecord) -> Result<OutputRecord, CompositorError> {
    let identifier = record.identifier;
    let mut trial = OutputLayout::default();
    trial.connect(record);
    trial
        .disconnect(identifier)
        .ok_or(CompositorError::Unavailable)
}

fn mode_of(record: &OutputRecord) -> Result<Mode, CompositorError> {
    let signed = |value| i32::try_from(value).map_err(|_| CompositorError::Unavailable);
    let size = (signed(record.pixel_width)?, signed(record.pixel_height)?);
    Ok(Mode {
        size: size.into(),
        refresh: signed(record.refresh_millihertz)?,
    })
}

fn scale_of(record: &OutputRecord) -> Result<Scale, CompositorError> {
    if record.scale.ceil() > f64::from(i32::MAX) {
        return Err(CompositorError::Unavailable);
    }
    Ok(Scale::Fractional(record.scale))
}

fn unplaced_output(name: String) -> Output {
    let properties = PhysicalProperties {
        size: (0, 0).into(),
        subpixel: Subpixel::Unknown,
        make: "openLDE".into(),
        model: "Virtual".into(),
        serial_number: "Unknown".into(),
    };
    Output::new(name, properties)
}

fn announce(output: &Output, (mode, scale): (Mode, Scale), geometry: Rectangle) {
    output.set_preferred(mode);
    output.change_current_state(
        Some(mode),
        Some(Transform::Normal),
        Some(scale),
        Some((geometry.x, geometry.y).into()),
    );
}

#[cfg(test)]
mod tests;
