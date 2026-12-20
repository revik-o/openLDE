use std::collections::BTreeMap;

use openlde_window_management::OutputIdentifier;
use smithay::utils::IsAlive;
use smithay::wayland::image_copy_capture::SessionRef;

#[derive(Default)]
pub(crate) struct DeliveryRecord {
    recipients: BTreeMap<OutputIdentifier, Vec<SessionRef>>,
}

impl DeliveryRecord {
    pub(super) fn take(&mut self, identifier: Option<OutputIdentifier>) -> Vec<SessionRef> {
        identifier
            .and_then(|identifier| self.recipients.remove(&identifier))
            .unwrap_or_default()
    }

    pub(super) fn store(&mut self, identifier: Option<OutputIdentifier>, sessions: &[SessionRef]) {
        identifier.into_iter().for_each(|identifier| {
            self.recipients.insert(identifier, sessions.to_vec());
        });
    }

    pub(super) fn prune(&mut self) {
        self.recipients
            .values_mut()
            .for_each(|sessions| sessions.retain(IsAlive::alive));
        self.recipients.retain(|_, sessions| !sessions.is_empty());
    }
}
