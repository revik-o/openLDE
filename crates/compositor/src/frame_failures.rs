const RETRY_LIMIT: u32 = 5;

#[derive(Default)]
pub struct FrameFailures {
    consecutive: u32,
}

impl FrameFailures {
    pub fn failed(&mut self) -> bool {
        self.consecutive = self.consecutive.saturating_add(1);
        self.consecutive <= RETRY_LIMIT
    }

    pub fn succeeded(&mut self) {
        self.consecutive = 0;
    }
}
