use std::ffi::OsStr;
use std::fs::create_dir_all;
use std::path::{Path, PathBuf};

use bon::Builder;

use crate::image_buffer::pixel_positions;
use crate::{ComparisonOutcome, ImageBuffer, ImageComparisonError, Rectangle};

const CHANGED_PIXEL: [u8; 4] = [255, 0, 255, 255];
const UNCHANGED_PIXEL: [u8; 4] = [0, 0, 0, 255];

#[derive(Builder)]
pub struct ImageComparison {
    #[builder(default)]
    channel_tolerance: u8,
    #[builder(default)]
    maximum_differing_pixels: usize,
    output_directory: Option<PathBuf>,
}

impl ImageComparison {
    pub fn compare(&self, actual: &ImageBuffer, approved: &ImageBuffer) -> ComparisonOutcome {
        if actual.dimensions() != approved.dimensions() {
            return ComparisonOutcome::SizeMismatch {
                actual: actual.dimensions(),
                approved: approved.dimensions(),
            };
        }
        let mut differences = actual.samples().zip(approved.samples()).filter_map(
            |((position, actual), (_, approved))| {
                self.pixels_differ(*actual, *approved).then_some(position)
            },
        );
        let Some((horizontal, vertical)) = differences.next() else {
            return ComparisonOutcome::Match;
        };
        let first_region = Rectangle::builder()
            .x(horizontal)
            .y(vertical)
            .width(1)
            .height(1)
            .build();
        let (region, count) =
            differences.fold((first_region, 1), |(mut region, count), position| {
                region.include(position);
                (region, count + 1)
            });
        if count <= self.maximum_differing_pixels {
            return ComparisonOutcome::Match;
        }
        ComparisonOutcome::Mismatch {
            differing_region: region,
            differing_pixels: count,
        }
    }

    pub fn compare_with_file(
        &self,
        actual: &ImageBuffer,
        approved_path: &Path,
    ) -> Result<ComparisonOutcome, ImageComparisonError> {
        let approved = ImageBuffer::read_png(approved_path)?;
        let outcome = self.compare(actual, &approved);
        if outcome != ComparisonOutcome::Match
            && let Some(output_directory) = &self.output_directory
        {
            let stem = approved_path
                .file_stem()
                .ok_or(ImageComparisonError::InvalidFileName)?;
            create_dir_all(output_directory)?;
            actual.write_png(&artifact_path(output_directory, stem, ".actual.png"))?;
            self.difference_image(actual, &approved)?
                .write_png(&artifact_path(output_directory, stem, ".difference.png"))?;
        }
        Ok(outcome)
    }

    fn pixels_differ(&self, actual: [u8; 4], approved: [u8; 4]) -> bool {
        actual
            .into_iter()
            .zip(approved)
            .any(|(actual, approved)| actual.abs_diff(approved) > self.channel_tolerance)
    }

    fn samples_differ(&self, actual: Option<&[u8; 4]>, approved: Option<&[u8; 4]>) -> bool {
        match (actual, approved) {
            (Some(actual), Some(approved)) => self.pixels_differ(*actual, *approved),
            (None, None) => false,
            (Some(_), None) | (None, Some(_)) => true,
        }
    }

    fn difference_image(
        &self,
        actual: &ImageBuffer,
        approved: &ImageBuffer,
    ) -> Result<ImageBuffer, ImageComparisonError> {
        let (actual_width, actual_height) = actual.dimensions();
        let (approved_width, approved_height) = approved.dimensions();
        let width = actual_width.max(approved_width);
        let height = actual_height.max(approved_height);
        let pixels = pixel_positions(width, height)
            .flat_map(|position| {
                let actual_sample = actual.sample_at(position);
                let approved_sample = approved.sample_at(position);
                if self.samples_differ(actual_sample, approved_sample) {
                    CHANGED_PIXEL
                } else {
                    UNCHANGED_PIXEL
                }
            })
            .collect();
        ImageBuffer::from_rgba(width, height, pixels)
    }
}

fn artifact_path(output_directory: &Path, stem: &OsStr, suffix: &str) -> PathBuf {
    let mut name = stem.to_owned();
    name.push(suffix);
    output_directory.join(name)
}
