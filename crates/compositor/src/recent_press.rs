use std::time::{Duration, Instant};

use bon::Builder;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::utils::Serial;

const PRESS_LIFETIME: Duration = Duration::from_secs(5);

#[derive(Builder)]
struct Press {
    client: ClientId,
    serial: Serial,
    button: Option<u32>,
    release: Option<Serial>,
    time: Instant,
    #[builder(default)]
    spent: bool,
}

impl Press {
    fn was_delivered(&self, serial: Serial, client: &ClientId) -> bool {
        self.client == *client && (self.serial == serial || self.release == Some(serial))
    }

    fn was_made_with(&self, button: u32, client: &ClientId) -> bool {
        self.button == Some(button) && self.client == *client
    }
}

#[derive(Default)]
pub(crate) struct RecentPress {
    latest: Option<Press>,
}

impl RecentPress {
    pub(crate) fn note_press(
        &mut self,
        (serial, button): (Serial, Option<u32>),
        recipient: Option<ClientId>,
    ) {
        self.latest = recipient.map(|client| {
            Press::builder()
                .client(client)
                .serial(serial)
                .maybe_button(button)
                .time(Instant::now())
                .build()
        });
    }

    pub(crate) fn note_release(
        &mut self,
        (serial, button): (Serial, u32),
        recipient: Option<ClientId>,
    ) {
        let released = recipient.and_then(|client| {
            self.latest
                .as_mut()
                .filter(|press| press.was_made_with(button, &client))
        });
        if let Some(press) = released {
            press.release = Some(serial);
        }
    }

    pub(crate) fn spend(
        &mut self,
        (serial, client): (Serial, &ClientId),
        holds_grab: bool,
    ) -> bool {
        let Some(press) = self
            .latest
            .as_mut()
            .filter(|press| press.was_delivered(serial, client))
        else {
            return false;
        };
        let fresh = !press.spent && press.time.elapsed() <= PRESS_LIFETIME;
        press.spent = true;
        fresh || holds_grab
    }
}
