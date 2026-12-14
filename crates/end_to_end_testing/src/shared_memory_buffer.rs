use std::fs::File;
use std::io::Write;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::FileExt;

use bon::bon;
use rustix::fs::{MemfdFlags, memfd_create};

use crate::colour::Colour;
use crate::rectangle::Rectangle;
use crate::test_client_error::TestClientError;

#[derive(Debug)]
pub struct SharedMemoryBuffer {
    pub(crate) file: File,
    dimensions: (u32, u32),
}

#[bon]
impl SharedMemoryBuffer {
    #[builder]
    pub fn new(width: u32, height: u32, colour: Colour) -> Result<Self, TestClientError> {
        let size = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(4))
            .filter(|size| *size > 0 && i32::try_from(*size).is_ok())
            .ok_or(TestClientError::InvalidDimensions)?;
        let descriptor = memfd_create("openlde-test-buffer", MemfdFlags::CLOEXEC)
            .map_err(|error| TestClientError::InputOutput(error.into()))?;
        let mut file = File::from(descriptor);
        let pixel_count =
            usize::try_from(size / 4).map_err(|_| TestClientError::InvalidDimensions)?;
        file.write_all(&colour.pixel.repeat(pixel_count))
            .map_err(TestClientError::InputOutput)?;
        Ok(Self {
            file,
            dimensions: (width, height),
        })
    }

    pub(crate) fn descriptor(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }

    pub(crate) fn signed_dimensions(&self) -> Result<(i32, i32), TestClientError> {
        let (width, height) = self.dimensions;
        i32::try_from(width)
            .ok()
            .zip(i32::try_from(height).ok())
            .ok_or(TestClientError::InvalidDimensions)
    }

    pub fn fill(&self, area: Rectangle, colour: Colour) -> Result<(), TestClientError> {
        let (width, height) = self.dimensions;
        let right = area.x.checked_add(area.width);
        let bottom = area.y.checked_add(area.height);
        if right.is_none_or(|right| right > width) || bottom.is_none_or(|bottom| bottom > height) {
            return Err(TestClientError::InvalidDimensions);
        }
        let row_length =
            usize::try_from(area.width).map_err(|_| TestClientError::InvalidDimensions)?;
        let row = colour.pixel.repeat(row_length);
        (area.y..area.y + area.height)
            .try_for_each(|line| {
                let offset = (u64::from(line) * u64::from(width) + u64::from(area.x)) * 4;
                self.file.write_all_at(&row, offset)
            })
            .map_err(TestClientError::InputOutput)
    }

    pub fn pixel_at(&self, x: u32, y: u32) -> Option<Colour> {
        let (width, height) = self.dimensions;
        if x >= width || y >= height {
            return None;
        }
        let offset = (u64::from(y) * u64::from(width) + u64::from(x)) * 4;
        let mut pixel = [0; 4];
        self.file.read_exact_at(&mut pixel, offset).ok()?;
        Some(Colour { pixel })
    }
}
