use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;

#[derive(Default)]
pub(crate) struct StaleFlips {
    awaited: Vec<CrtcHandle>,
}

impl StaleFlips {
    pub(crate) fn screen_dropped(&mut self, crtc: CrtcHandle, flip_pending: bool) {
        if flip_pending && !self.is_awaited(crtc) {
            self.awaited.push(crtc);
        }
    }

    pub(crate) fn is_awaited(&self, crtc: CrtcHandle) -> bool {
        self.awaited.contains(&crtc)
    }

    pub(crate) fn absorb(&mut self, crtc: CrtcHandle) -> bool {
        let awaited = self.is_awaited(crtc);
        self.awaited.retain(|other| *other != crtc);
        awaited
    }
}

#[cfg(test)]
mod tests;
