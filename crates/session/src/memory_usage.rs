use std::fs::read_to_string;

const STATUS_FILE: &str = "/proc/self/status";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryUsage {
    resident_kibibytes: u64,
    peak_kibibytes: u64,
}

impl MemoryUsage {
    pub fn of_process() -> Option<MemoryUsage> {
        read_to_string(STATUS_FILE)
            .ok()
            .and_then(|status| MemoryUsage::from_status(&status))
    }

    pub fn from_status(status: &str) -> Option<MemoryUsage> {
        Some(MemoryUsage {
            resident_kibibytes: kibibytes_of(status, "VmRSS:")?,
            peak_kibibytes: kibibytes_of(status, "VmHWM:")?,
        })
    }

    pub fn resident_kibibytes(&self) -> u64 {
        self.resident_kibibytes
    }

    pub fn peak_kibibytes(&self) -> u64 {
        self.peak_kibibytes
    }
}

fn kibibytes_of(status: &str, label: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(label))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|number| number.parse().ok())
}
