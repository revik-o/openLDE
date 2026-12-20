use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::FailureReason;

pub enum FrameOutcome {
    Ready(Vec<u8>),
    Failed(FailureReason),
}

impl FrameOutcome {
    pub fn failure(&self) -> Option<FailureReason> {
        match self {
            Self::Failed(reason) => Some(*reason),
            Self::Ready(_) => None,
        }
    }

    pub fn ready_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Ready(bytes) => Some(bytes),
            Self::Failed(_) => None,
        }
    }
}
