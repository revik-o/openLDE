use std::ops::RangeInclusive;

use bon::Builder;

use crate::IconRequest;
use crate::directory_kind::DirectoryKind;
use crate::ini_document::IniSection;

const DEFAULT_THRESHOLD: u32 = 2;

#[derive(Builder, Clone, Debug)]
pub(crate) struct ThemeDirectory {
    #[builder(into)]
    pub(crate) path: String,
    kind: DirectoryKind,
    size: u32,
    scale: u32,
    minimum_size: u32,
    maximum_size: u32,
    threshold: u32,
}

impl ThemeDirectory {
    pub(crate) fn from_section(path: &str, section: &IniSection) -> Option<Self> {
        let size = number(section, "Size")?;
        Some(
            Self::builder()
                .path(path)
                .kind(
                    section
                        .get("Type")
                        .map_or(DirectoryKind::Threshold, |value| {
                            DirectoryKind::parse(value)
                        }),
                )
                .size(size)
                .scale(number(section, "Scale").unwrap_or(1))
                .minimum_size(number(section, "MinSize").unwrap_or(size))
                .maximum_size(number(section, "MaxSize").unwrap_or(size))
                .threshold(number(section, "Threshold").unwrap_or(DEFAULT_THRESHOLD))
                .build(),
        )
    }

    pub(crate) fn matches(&self, request: &IconRequest) -> bool {
        self.scale == request.scale && self.size_range().contains(&request.size)
    }

    pub(crate) fn distance(&self, request: &IconRequest) -> u32 {
        let wanted = request.size.saturating_mul(request.scale);
        let low = (*self.size_range().start()).saturating_mul(self.scale);
        let high = (*self.size_range().end()).saturating_mul(self.scale);
        low.saturating_sub(wanted).max(wanted.saturating_sub(high))
    }

    fn size_range(&self) -> RangeInclusive<u32> {
        match self.kind {
            DirectoryKind::Fixed => self.size..=self.size,
            DirectoryKind::Scalable => self.minimum_size..=self.maximum_size,
            DirectoryKind::Threshold => {
                self.size.saturating_sub(self.threshold)..=self.size.saturating_add(self.threshold)
            }
        }
    }
}

fn number(section: &IniSection, key: &str) -> Option<u32> {
    section.get(key).and_then(|value| value.parse().ok())
}
