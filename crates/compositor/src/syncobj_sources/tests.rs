use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay::reexports::calloop::{EventLoop, RegistrationToken};
use smithay::reexports::wayland_server::Display;
use smithay::reexports::wayland_server::backend::{ClientData, ClientId};

use super::SyncobjSources;

struct NoData;

impl ClientData for NoData {}

fn connect_client(display: &Display<()>) -> ClientId {
    let (server_end, _client_end) = UnixStream::pair().expect("socket pair");
    display
        .handle()
        .insert_client(server_end, Arc::new(NoData))
        .expect("client")
        .id()
}

fn token(event_loop: &EventLoop<'static, ()>) -> RegistrationToken {
    event_loop
        .handle()
        .insert_source(
            Timer::from_duration(Duration::from_secs(60)),
            |_, (), ()| TimeoutAction::Drop,
        )
        .expect("timer source")
}

fn record_source(
    sources: &mut SyncobjSources,
    client: &ClientId,
    event_loop: &EventLoop<'static, ()>,
) -> (u64, RegistrationToken) {
    let key = sources.reserve_key();
    let token = token(event_loop);
    sources.record((client.clone(), key), token);
    (key, token)
}

fn sorted(mut tokens: Vec<RegistrationToken>) -> Vec<RegistrationToken> {
    tokens.sort_by_key(|token| format!("{token:?}"));
    tokens
}

#[test]
fn sources_of_a_disconnected_client_are_taken() {
    let display = Display::<()>::new().expect("display");
    let event_loop = EventLoop::<()>::try_new().expect("event loop");
    let (first, second) = (connect_client(&display), connect_client(&display));
    let mut sources = SyncobjSources::default();
    let first_tokens = vec![
        record_source(&mut sources, &first, &event_loop).1,
        record_source(&mut sources, &first, &event_loop).1,
    ];
    let second_tokens = vec![record_source(&mut sources, &second, &event_loop).1];
    let taken = sorted(sources.take_client(&first));
    let taken_again = sources.take_client(&first);
    let remaining = sources.take_client(&second);
    assert_eq!(
        (taken, taken_again.len(), remaining),
        (sorted(first_tokens), 0, second_tokens),
        "a client's sources are taken once, and another client's sources stay"
    );
}

#[test]
fn a_fired_source_is_forgotten() {
    let display = Display::<()>::new().expect("display");
    let event_loop = EventLoop::<()>::try_new().expect("event loop");
    let client = connect_client(&display);
    let mut sources = SyncobjSources::default();
    let (fired_key, _) = record_source(&mut sources, &client, &event_loop);
    let (_, pending) = record_source(&mut sources, &client, &event_loop);
    sources.forget(&client, fired_key);
    assert_eq!(
        sources.take_client(&client),
        vec![pending],
        "a source that fired is no longer cancelled when its client disconnects"
    );
}
