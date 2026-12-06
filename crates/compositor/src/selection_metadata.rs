use std::mem::take;

use smithay::wayland::selection::data_device::clear_data_device_selection;
use smithay::wayland::selection::primary_selection::clear_primary_selection;
use smithay::wayland::selection::{SelectionSource, SelectionTarget};

use crate::compositor_state::HeadlessState;

const MAXIMUM_MIME_TYPE_BYTES: usize = 255;

fn is_valid_mime_type(mime_type: &str) -> bool {
    !mime_type.is_empty()
        && mime_type.len() <= MAXIMUM_MIME_TYPE_BYTES
        && mime_type
            .chars()
            .all(|character| character.is_ascii_graphic() || character == ' ')
}

fn has_valid_metadata(source: &SelectionSource) -> bool {
    source
        .mime_types()
        .iter()
        .all(|mime_type| is_valid_mime_type(mime_type))
}

impl HeadlessState {
    pub(crate) fn record_selection_source(
        &mut self,
        target: SelectionTarget,
        source: Option<&SelectionSource>,
    ) {
        self.published_selections
            .retain(|(published, _)| *published != target);
        self.published_selections
            .extend(source.map(|source| (target, source.clone())));
    }

    pub(crate) fn clear_selections(&mut self) {
        clear_data_device_selection(&self.display, &self.seat);
        clear_primary_selection(&self.display, &self.seat);
        self.published_selections.clear();
    }

    pub(crate) fn drop_rejected_selections(&mut self) {
        let (valid, rejected): (Vec<_>, Vec<_>) = take(&mut self.published_selections)
            .into_iter()
            .partition(|(_, source)| has_valid_metadata(source));
        self.published_selections = valid;
        rejected.into_iter().for_each(|(target, _)| match target {
            SelectionTarget::Clipboard => {
                clear_data_device_selection(&self.display, &self.seat);
            }
            SelectionTarget::Primary => clear_primary_selection(&self.display, &self.seat),
        });
    }
}
