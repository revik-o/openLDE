use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_device_manager_v1::{
    Event as ManagerEvent, ZwpPrimarySelectionDeviceManagerV1 as Manager,
};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_device_v1::{
    EVT_DATA_OFFER_OPCODE, Event as DeviceEvent, ZwpPrimarySelectionDeviceV1 as Device,
};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_offer_v1::{
    Event as OfferEvent, ZwpPrimarySelectionOfferV1 as Offer,
};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_source_v1::{
    Event as SourceEvent, ZwpPrimarySelectionSourceV1 as Source,
};

use crate::selection_protocol_macro::implement_selection_protocol;

implement_selection_protocol!(PrimaryProtocol, get_device, create_source, 1..=1);
