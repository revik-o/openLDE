use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use bon::Builder;
use png::{BitDepth, ColorType, Decoder, Encoder, Transformations};

use crate::ImageComparisonError;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct ImageBuffer {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl ImageBuffer {
    pub fn from_rgba(
        width: u32,
        height: u32,
        rgba_bytes: Vec<u8>,
    ) -> Result<Self, ImageComparisonError> {
        let bytes = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|count| count.checked_mul(4))
            .and_then(|count| usize::try_from(count).ok());
        if bytes != Some(rgba_bytes.len()) || rgba_bytes.is_empty() {
            return Err(ImageComparisonError::InvalidPixels);
        }
        Ok(Self::builder()
            .width(width)
            .height(height)
            .pixels(rgba_bytes)
            .build())
    }

    pub(crate) fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub(crate) fn samples(&self) -> impl Iterator<Item = ((u32, u32), &[u8; 4])> {
        pixel_positions(self.width, self.height).zip(self.rgba_samples())
    }

    pub(crate) fn sample_at(&self, (horizontal, vertical): (u32, u32)) -> Option<&[u8; 4]> {
        if horizontal >= self.width || vertical >= self.height {
            return None;
        }
        let index = u64::from(vertical) * u64::from(self.width) + u64::from(horizontal);
        self.rgba_samples().get(usize::try_from(index).ok()?)
    }

    fn rgba_samples(&self) -> &[[u8; 4]] {
        let (samples, _) = self.pixels.as_chunks();
        samples
    }

    pub(crate) fn read_png(path: &Path) -> Result<Self, ImageComparisonError> {
        let mut decoder = Decoder::new(BufReader::new(File::open(path)?));
        decoder.set_transformations(Transformations::normalize_to_color8());
        let mut reader = decoder.read_info()?;
        let size = reader
            .output_buffer_size()
            .ok_or(ImageComparisonError::InvalidPixels)?;
        let mut bytes = vec![0; size];
        let frame = reader.next_frame(&mut bytes)?;
        reader.finish()?;
        bytes.truncate(frame.buffer_size());
        let bytes = normalize_rgba(bytes, frame.color_type)?;
        Self::from_rgba(frame.width, frame.height, bytes)
    }

    pub(crate) fn write_png(&self, path: &Path) -> Result<(), ImageComparisonError> {
        let mut encoder =
            Encoder::new(BufWriter::new(File::create(path)?), self.width, self.height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        writer.finish()?;
        Ok(())
    }
}

pub(crate) fn pixel_positions(width: u32, height: u32) -> impl Iterator<Item = (u32, u32)> {
    (0..height).flat_map(move |vertical| (0..width).map(move |horizontal| (horizontal, vertical)))
}

fn normalize_rgba(bytes: Vec<u8>, colour: ColorType) -> Result<Vec<u8>, ImageComparisonError> {
    if colour == ColorType::Rgba {
        return Ok(bytes);
    }
    let pixels: Result<Vec<[u8; 4]>, ImageComparisonError> = bytes
        .chunks_exact(colour.samples())
        .map(|pixel| match (colour, pixel) {
            (ColorType::Rgb, &[red, green, blue]) => Ok([red, green, blue, 255]),
            (ColorType::GrayscaleAlpha, &[level, alpha]) => Ok([level, level, level, alpha]),
            (ColorType::Grayscale, &[level]) => Ok([level, level, level, 255]),
            _ => Err(ImageComparisonError::InvalidPixels),
        })
        .collect();
    Ok(pixels?.into_flattened())
}
