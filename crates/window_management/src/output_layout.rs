use bon::Builder;

use crate::{OutputIdentifier, OutputRecord, Rectangle, ReservedEdges, Size};

#[derive(Builder)]
struct ConnectedOutput {
    record: OutputRecord,
    logical_size: Size,
    #[builder(default)]
    reserved_edges: ReservedEdges,
}

#[derive(Default)]
pub struct OutputLayout {
    outputs: Vec<ConnectedOutput>,
}

impl OutputLayout {
    pub fn connect(&mut self, record: OutputRecord) {
        let identifier = record.identifier;
        let Some(logical_size) = record
            .logical_size()
            .filter(|size| self.has_room_for(identifier, size.width))
        else {
            return;
        };
        if let Some(output) = self.mutable_output(identifier) {
            output.record = record;
            output.logical_size = logical_size;
        } else {
            let output = ConnectedOutput::builder()
                .record(record)
                .logical_size(logical_size)
                .build();
            self.outputs.push(output);
        }
    }

    pub fn disconnect(&mut self, identifier: OutputIdentifier) -> Option<OutputRecord> {
        let position = self
            .outputs
            .iter()
            .position(|output| output.record.identifier == identifier)?;
        Some(self.outputs.remove(position).record)
    }

    pub fn logical_geometry(&self, identifier: OutputIdentifier) -> Option<Rectangle> {
        self.placed_output(identifier).map(|(_, geometry)| geometry)
    }

    pub fn output_at(&self, horizontal: f64, vertical: f64) -> Option<OutputIdentifier> {
        self.placed_outputs()
            .find(|(_, geometry)| geometry.contains(horizontal, vertical))
            .map(|(output, _)| output.record.identifier)
    }

    pub fn reserve(&mut self, identifier: OutputIdentifier, edges: ReservedEdges) {
        if let Some(output) = self.mutable_output(identifier) {
            output.reserved_edges = edges;
        }
    }

    pub fn usable_area(&self, identifier: OutputIdentifier) -> Option<Rectangle> {
        self.placed_output(identifier)
            .map(|(output, geometry)| output.reserved_edges.shrink(geometry))
    }

    fn placed_outputs(&self) -> impl Iterator<Item = (&ConnectedOutput, Rectangle)> {
        self.outputs.iter().scan(0_i32, |left_edge, output| {
            let geometry = Rectangle::builder()
                .x(*left_edge)
                .y(0)
                .width(output.logical_size.width)
                .height(output.logical_size.height)
                .build();
            *left_edge = left_edge.saturating_add(geometry.width);
            Some((output, geometry))
        })
    }

    fn placed_output(&self, identifier: OutputIdentifier) -> Option<(&ConnectedOutput, Rectangle)> {
        self.placed_outputs()
            .find(|(output, _)| output.record.identifier == identifier)
    }

    fn has_room_for(&self, identifier: OutputIdentifier, width: i32) -> bool {
        self.outputs
            .iter()
            .filter(|output| output.record.identifier != identifier)
            .try_fold(width, |total, output| {
                total.checked_add(output.logical_size.width)
            })
            .is_some()
    }

    fn mutable_output(&mut self, identifier: OutputIdentifier) -> Option<&mut ConnectedOutput> {
        self.outputs
            .iter_mut()
            .find(|output| output.record.identifier == identifier)
    }
}
