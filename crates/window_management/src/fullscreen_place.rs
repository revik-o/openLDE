use bon::Builder;

use crate::output_removal::{fitted, overlaps};
use crate::output_return::ReturnPlace;
use crate::{Rectangle, WindowIdentifier, WindowList};

#[derive(Builder, Clone, Debug)]
pub(crate) struct FullscreenPlace {
    output: String,
    return_output: String,
    return_area: Rectangle,
    floating: Option<Rectangle>,
    #[builder(default)]
    returns_later: bool,
}

impl FullscreenPlace {
    pub(crate) fn unplugged_return(&self, maximized: bool) -> Option<ReturnPlace> {
        self.returns_later.then(|| {
            ReturnPlace::builder()
                .output(self.return_output.clone())
                .maybe_offset(self.floating.map(|floating| {
                    (
                        floating.x.saturating_sub(self.return_area.x),
                        floating.y.saturating_sub(self.return_area.y),
                    )
                }))
                .maximized(maximized)
                .fullscreen(false)
                .build()
        })
    }
}

impl WindowList {
    pub fn remember_fullscreen_outputs(
        &mut self,
        identifier: WindowIdentifier,
        (output, return_output, return_area): (String, String, Rectangle),
    ) {
        let Some(record) = self.mutable_record(identifier) else {
            return;
        };
        if let Some(place) = &mut record.fullscreen_place {
            place.output = output;
        } else {
            record.fullscreen_place = Some(
                FullscreenPlace::builder()
                    .output(output)
                    .return_output(return_output)
                    .return_area(return_area)
                    .maybe_floating(record.floating_geometry)
                    .build(),
            );
        }
    }

    pub fn fullscreen_outputs(&self, identifier: WindowIdentifier) -> Option<(&str, &str)> {
        let place = self
            .bottom_to_top()
            .find(|record| record.identifier == identifier)?
            .fullscreen_place
            .as_ref()?;
        Some((&place.output, &place.return_output))
    }

    pub fn keep_fullscreen_return(&mut self, identifier: WindowIdentifier) {
        if let Some(place) = self
            .mutable_record(identifier)
            .and_then(|record| record.fullscreen_place.as_mut())
        {
            place.returns_later = true;
        }
    }

    pub fn restore_fullscreen_place(
        &mut self,
        identifier: WindowIdentifier,
        (area, usable_area, return_present): (Rectangle, Rectangle, bool),
    ) {
        let Some(record) = self.mutable_record(identifier) else {
            return;
        };
        let Some(place) = record.fullscreen_place.as_mut() else {
            return;
        };
        place.returns_later = !return_present;
        record.floating_geometry = place.floating.map(|floating| {
            let returned = floating.translated((place.return_area, area));
            if overlaps(returned, area) {
                returned
            } else {
                fitted(returned, usable_area)
            }
        });
        if record.maximized_geometry.is_some() {
            record.maximized_geometry = Some(usable_area);
        }
        record.return_place = None;
    }
}
