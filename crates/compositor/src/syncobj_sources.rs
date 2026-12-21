use std::collections::HashMap;

use smithay::reexports::calloop::RegistrationToken;
use smithay::reexports::wayland_server::backend::ClientId;

#[derive(Default)]
pub(crate) struct SyncobjSources {
    next_key: u64,
    by_client: HashMap<ClientId, HashMap<u64, RegistrationToken>>,
}

impl SyncobjSources {
    pub(crate) fn reserve_key(&mut self) -> u64 {
        self.next_key += 1;
        self.next_key
    }

    pub(crate) fn record(&mut self, (client, key): (ClientId, u64), token: RegistrationToken) {
        self.by_client.entry(client).or_default().insert(key, token);
    }

    pub(crate) fn forget(&mut self, client: &ClientId, key: u64) {
        if let Some(sources) = self.by_client.get_mut(client) {
            sources.remove(&key);
            if sources.is_empty() {
                self.by_client.remove(client);
            }
        }
    }

    pub(crate) fn take_client(&mut self, client: &ClientId) -> Vec<RegistrationToken> {
        self.by_client
            .remove(client)
            .into_iter()
            .flat_map(HashMap::into_values)
            .collect()
    }
}

#[cfg(test)]
mod tests;
