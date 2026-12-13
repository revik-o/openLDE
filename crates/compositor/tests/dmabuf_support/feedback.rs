use std::collections::BTreeSet;
use std::fs::File;
use std::io::Result as InputOutputResult;
use std::os::fd::OwnedFd;
use std::os::unix::fs::FileExt;

use bon::Builder;
use wayland_protocols::wp::linux_dmabuf::zv1::client::zwp_linux_dmabuf_feedback_v1::Event;

const ENTRY_LENGTH: usize = 16;
const INDEX_LENGTH: usize = 2;

#[derive(Builder, Clone, Default)]
pub struct Feedback {
    #[builder(default)]
    main_device: Vec<u8>,
    #[builder(default)]
    table: Vec<(u32, u64)>,
    #[builder(default)]
    indices: Vec<u16>,
    #[builder(default)]
    done: bool,
}

impl Feedback {
    pub fn record(&mut self, event: Event) {
        match event {
            Event::MainDevice { device } => self.main_device = device,
            Event::FormatTable {
                fd: descriptor,
                size,
            } => self.table = read_table(descriptor, size).unwrap_or_default(),
            Event::TrancheFormats { indices } => self.indices.extend(
                indices
                    .as_chunks::<INDEX_LENGTH>()
                    .0
                    .iter()
                    .copied()
                    .map(u16::from_ne_bytes),
            ),
            Event::Done => self.done = true,
            _ => {}
        }
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn main_device(&self) -> &[u8] {
        &self.main_device
    }

    pub fn tranche_formats(&self) -> BTreeSet<(u32, u64)> {
        self.indices
            .iter()
            .filter_map(|index| self.table.get(usize::from(*index)))
            .copied()
            .collect()
    }
}

fn read_table(descriptor: OwnedFd, size: u32) -> InputOutputResult<Vec<(u32, u64)>> {
    let mut bytes = vec![0; size as usize];
    File::from(descriptor).read_exact_at(&mut bytes, 0)?;
    let (entries, _) = bytes.as_chunks::<ENTRY_LENGTH>();
    Ok(entries.iter().filter_map(entry).collect())
}

fn entry(bytes: &[u8; ENTRY_LENGTH]) -> Option<(u32, u64)> {
    let format = bytes.first_chunk()?;
    let modifier = bytes.last_chunk()?;
    Some((u32::from_ne_bytes(*format), u64::from_ne_bytes(*modifier)))
}
