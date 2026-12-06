#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresentationFeedback {
    Presented { refresh_nanoseconds: u32 },
    Discarded,
}
