use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_frame_v1::FailureReason;

#[derive(Clone, Copy, Debug)]
pub enum Finish {
    Ready,
    Failed(FailureReason),
}
