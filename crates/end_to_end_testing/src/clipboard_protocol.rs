use wayland_client::protocol::wl_data_device::{
    EVT_DATA_OFFER_OPCODE, Event as DeviceEvent, WlDataDevice as Device,
};
use wayland_client::protocol::wl_data_device_manager::{
    Event as ManagerEvent, WlDataDeviceManager as Manager,
};
use wayland_client::protocol::wl_data_offer::{Event as OfferEvent, WlDataOffer as Offer};
use wayland_client::protocol::wl_data_source::{Event as SourceEvent, WlDataSource as Source};

use crate::selection_protocol_macro::implement_selection_protocol;

implement_selection_protocol!(
    ClipboardProtocol,
    get_data_device,
    create_data_source,
    1..=3
);
