use std::sync::{Arc, Mutex, PoisonError};

use bon::Builder;
use wayland_client::Proxy;
use wayland_client::protocol::wl_callback::WlCallback;
use wayland_client::protocol::wl_surface::{Request as SurfaceRequest, WlSurface};
use wayland_protocols::wp::presentation_time::client::wp_presentation::{
    Request as PresentationRequest, WpPresentation,
};
use wayland_protocols::wp::presentation_time::client::wp_presentation_feedback::WpPresentationFeedback;

use crate::presentation_feedback::PresentationFeedback;
use crate::presentation_log::PresentationLog;
use crate::synchronize_flag::SynchronizeFlag;

#[derive(Builder, Debug, Default)]
pub(crate) struct FrameRequests {
    presentation: Option<WpPresentation>,
    #[builder(default)]
    callback: Mutex<Arc<SynchronizeFlag>>,
    #[builder(default)]
    feedback: Mutex<Arc<PresentationLog>>,
}

impl FrameRequests {
    pub(crate) fn request_callback(&self, surface: &WlSurface) {
        let flag = renew(&self.callback);
        let _ = surface.send_constructor::<WlCallback>(SurfaceRequest::Frame {}, flag);
        surface.commit();
    }

    pub(crate) fn callback_done(&self) -> bool {
        latest(&self.callback).is_done()
    }

    pub(crate) fn request_feedback(&self, surface: &WlSurface) {
        let log = renew(&self.feedback);
        if let Some(presentation) = &self.presentation {
            let request = PresentationRequest::Feedback {
                surface: surface.clone(),
            };
            let _ = presentation.send_constructor::<WpPresentationFeedback>(request, log);
        }
        surface.commit();
    }

    pub(crate) fn feedback(&self) -> Option<PresentationFeedback> {
        latest(&self.feedback).outcome()
    }
}

fn renew<Value: Default>(slot: &Mutex<Arc<Value>>) -> Arc<Value> {
    let fresh = Arc::<Value>::default();
    *slot.lock().unwrap_or_else(PoisonError::into_inner) = fresh.clone();
    fresh
}

fn latest<Value>(slot: &Mutex<Arc<Value>>) -> Arc<Value> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
