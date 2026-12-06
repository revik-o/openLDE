macro_rules! implement_selection_protocol {
    ($protocol:ident, $get_device:ident, $create_source:ident, $versions:expr) => {
        use bon::Builder;
        use wayland_client::protocol::wl_seat::WlSeat;
        use wayland_client::{Connection, Dispatch, QueueHandle, event_created_child};

        use crate::event_log::EventLog;
        use crate::flush_requests::flush_requests;
        use crate::registry_watch::RegistryWatch;
        use crate::selection_protocol::SelectionProtocol;
        use crate::selection_slot::SelectionSlot;
        use crate::source_payload::SourcePayload;
        use crate::window_dispatch::WindowDispatch;

        #[derive(Builder, Debug)]
        pub(crate) struct $protocol {
            manager: Manager,
            device: Device,
            slot: SelectionSlot<Offer>,
        }

        impl SelectionProtocol for $protocol {
            type Offer = Offer;

            fn bind(
                registry_watch: &RegistryWatch,
                seat: &WlSeat,
                handle: &QueueHandle<WindowDispatch>,
            ) -> Option<Self> {
                let manager: Manager = registry_watch.bind(handle, $versions).ok()?;
                let slot = SelectionSlot::default();
                let device = manager.$get_device(seat, handle, slot.clone());
                Some(
                    Self::builder()
                        .manager(manager)
                        .device(device)
                        .slot(slot)
                        .build(),
                )
            }

            fn slot(&self) -> &SelectionSlot<Offer> {
                &self.slot
            }

            fn publish(&self, payload: SourcePayload, handle: &QueueHandle<WindowDispatch>) {
                let mime_type = payload.mime_type().to_owned();
                let source = self.manager.$create_source(handle, payload);
                source.offer(mime_type);
                self.device.set_selection(Some(&source), 0);
                flush_requests(&self.device);
            }
        }

        impl Dispatch<Manager, ()> for WindowDispatch {
            fn event(
                _state: &mut Self,
                _manager: &Manager,
                _event: ManagerEvent,
                _data: &(),
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
            }
        }

        impl Dispatch<Device, SelectionSlot<Offer>> for WindowDispatch {
            fn event(
                _state: &mut Self,
                _device: &Device,
                event: DeviceEvent,
                slot: &SelectionSlot<Offer>,
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
                if let DeviceEvent::Selection { id } = event {
                    slot.replace(id);
                }
            }

            event_created_child!(WindowDispatch, Device, [
                EVT_DATA_OFFER_OPCODE => (Offer, EventLog::<String>::default()),
            ]);
        }

        impl Dispatch<Offer, EventLog<String>> for WindowDispatch {
            fn event(
                _state: &mut Self,
                _offer: &Offer,
                event: OfferEvent,
                types: &EventLog<String>,
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
                if let OfferEvent::Offer { mime_type } = event {
                    types.push(mime_type);
                }
            }
        }

        impl Dispatch<Source, SourcePayload> for WindowDispatch {
            fn event(
                _state: &mut Self,
                _source: &Source,
                event: SourceEvent,
                payload: &SourcePayload,
                _connection: &Connection,
                _queue: &QueueHandle<Self>,
            ) {
                if let SourceEvent::Send {
                    mime_type,
                    fd: descriptor,
                } = event
                {
                    payload.deliver(&mime_type, descriptor);
                }
            }
        }
    };
}

pub(crate) use implement_selection_protocol;
