use std::collections::HashSet;
use std::mem::replace;

use smithay::input::Seat;
use smithay::reexports::wayland_protocols::wp::primary_selection::zv1::server::zwp_primary_selection_device_v1::ZwpPrimarySelectionDeviceV1;
use smithay::reexports::wayland_server::backend::ObjectId;
use smithay::reexports::wayland_server::protocol::wl_data_device::WlDataDevice;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, Resource};
use smithay::wayland::selection::data_device::set_data_device_focus;
use smithay::wayland::selection::primary_selection::set_primary_focus;

use crate::compositor_state::HeadlessState;

const SELECTION_DEVICE_INTERFACES: [&str; 2] =
    ["wl_data_device", "zwp_primary_selection_device_v1"];

impl HeadlessState {
    pub(crate) fn follow_selection_focus(
        &mut self,
        seat: &Seat<Self>,
        focused: Option<&WlSurface>,
    ) {
        self.drop_rejected_selections();
        let client = focused.and_then(Resource::client);
        let previous = replace(&mut self.selection_focus, client.clone());
        let changed = previous != client;
        if changed {
            previous
                .iter()
                .for_each(|lost| self.withdraw_selection(lost));
        }
        set_data_device_focus(&self.display, seat, client.clone());
        set_primary_focus(&self.display, seat, client.clone());
        if changed {
            self.known_selection_devices = client
                .iter()
                .flat_map(|focused| self.selection_device_identifiers(focused))
                .collect();
        }
    }

    pub(crate) fn refresh_selection_offers(&mut self) {
        self.drop_rejected_selections();
        let Some(client) = self.selection_focus.clone() else {
            return;
        };
        let devices: HashSet<ObjectId> = self
            .selection_device_identifiers(&client)
            .into_iter()
            .collect();
        let created = !devices.is_subset(&self.known_selection_devices);
        self.known_selection_devices = devices;
        if created {
            self.offer_again(client);
        }
    }

    fn offer_again(&self, client: Client) {
        set_data_device_focus(&self.display, &self.seat, None);
        set_primary_focus(&self.display, &self.seat, None);
        set_data_device_focus(&self.display, &self.seat, Some(client.clone()));
        set_primary_focus(&self.display, &self.seat, Some(client));
    }

    fn withdraw_selection(&self, client: &Client) {
        let identifiers = self.selection_device_identifiers(client);
        identifiers
            .iter()
            .filter_map(|identifier| WlDataDevice::from_id(&self.display, identifier.clone()).ok())
            .for_each(|device| device.selection(None));
        identifiers
            .iter()
            .filter_map(|identifier| {
                ZwpPrimarySelectionDeviceV1::from_id(&self.display, identifier.clone()).ok()
            })
            .for_each(|device| device.selection(None));
    }

    fn selection_device_identifiers(&self, client: &Client) -> Vec<ObjectId> {
        let mut identifiers = Vec::new();
        let _ = self
            .display
            .backend_handle()
            .with_all_objects_for(client.id(), |identifier| {
                if SELECTION_DEVICE_INTERFACES.contains(&identifier.interface().name) {
                    identifiers.push(identifier);
                }
            });
        identifiers
    }
}
