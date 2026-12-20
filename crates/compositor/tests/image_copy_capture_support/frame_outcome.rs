use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::FailureReason;

use super::DamageRegion;

pub enum FrameOutcome {
    Ready(Vec<u8>, Vec<DamageRegion>),
    Failed(FailureReason),
}

impl FrameOutcome {
    pub fn failure(&self) -> Option<FailureReason> {
        match self {
            Self::Failed(reason) => Some(*reason),
            Self::Ready(..) => None,
        }
    }

    pub fn ready_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Ready(bytes, _) => Some(bytes),
            Self::Failed(_) => None,
        }
    }

    pub fn damage(&self) -> &[DamageRegion] {
        match self {
            Self::Ready(_, damage) => damage,
            Self::Failed(_) => &[],
        }
    }
}
