use std::io::Result as InputOutputResult;

use smithay::reexports::calloop::PostAction;
use smithay::reexports::wayland_server::Client;
use tracing::warn;

fn report_client_insertion(insertion: InputOutputResult<Client>) {
    if let Err(error) = insertion {
        warn!(%error, "could not insert an accepted client");
    }
}

pub(crate) fn accept_inserted_client(insertion: InputOutputResult<Client>) -> PostAction {
    report_client_insertion(insertion);
    PostAction::Continue
}

#[cfg(test)]
mod tests;
