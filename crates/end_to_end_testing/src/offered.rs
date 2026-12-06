use std::os::fd::AsFd;

use wayland_client::Proxy;
use wayland_client::protocol::wl_data_offer::WlDataOffer;
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_offer_v1::ZwpPrimarySelectionOfferV1;

use crate::event_log::EventLog;
use crate::flush_requests::flush_requests;

pub(crate) trait Offered: Proxy + Clone + Send + Sync + 'static {
    fn send_receive(&self, mime_type: &str, descriptor: &impl AsFd);

    fn request_receive(&self, mime_type: &str, descriptor: &impl AsFd) {
        self.send_receive(mime_type, descriptor);
        flush_requests(self);
    }

    fn mime_types(&self) -> Vec<String> {
        self.data::<EventLog<String>>()
            .map(EventLog::snapshot)
            .unwrap_or_default()
    }
}

impl Offered for WlDataOffer {
    fn send_receive(&self, mime_type: &str, descriptor: &impl AsFd) {
        self.receive(mime_type.to_owned(), descriptor.as_fd());
    }
}

impl Offered for ZwpPrimarySelectionOfferV1 {
    fn send_receive(&self, mime_type: &str, descriptor: &impl AsFd) {
        self.receive(mime_type.to_owned(), descriptor.as_fd());
    }
}
