use std::thread::sleep;
use std::time::Duration;

use openlde_compositor::RunningCompositor;

use super::{FocusClient, LEFT_BUTTON, centre_of, newest_geometry, start_popup_compositor};

pub(super) const RIGHT_BUTTON: u32 = 0x111;
const PAST_THE_PRESS_LIFETIME: Duration = Duration::from_millis(5500);

type Outcome = (usize, Vec<Option<&'static str>>);

pub(super) fn client_under_pointer(running: &RunningCompositor) -> Option<FocusClient> {
    let client = FocusClient::with_focused_window(running.socket_path())?;
    let (x, y) = centre_of(newest_geometry(running)?);
    running.move_pointer_to(x, y).ok()?;
    Some(client)
}

fn refusal_of(client: &FocusClient) -> Outcome {
    (1, client.focus_history())
}

fn request_menu(client: &mut FocusClient) -> Option<Outcome> {
    let _menu = client.request_popup(("menu", true))?;
    client.settle()?;
    Some((client.dismissed_popups(), client.focus_history()))
}

#[test]
fn unused_press_serial_is_refused_after_it_expires() {
    let running = start_popup_compositor("popup-expired").expect("start headless compositor");
    let mut client = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that has keyboard focus");
    client
        .press_key(&running)
        .expect("press a key in the focused client");
    sleep(PAST_THE_PRESS_LIFETIME);
    let refusal = refusal_of(&client);

    let outcome = request_menu(&mut client).expect("request a menu with the old press serial");

    assert_eq!(
        outcome, refusal,
        "an unused but expired press serial must get popup_done and leave keyboard focus"
    );
}

#[test]
fn release_after_a_long_hold_does_not_revive_the_press() {
    let running = start_popup_compositor("popup-long-hold").expect("start headless compositor");
    let mut client = client_under_pointer(&running).expect("map a window under the pointer");
    client
        .press_button(&running, LEFT_BUTTON)
        .expect("press a button on the window");
    sleep(PAST_THE_PRESS_LIFETIME);
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the button");
    client.settle().expect("receive the button release");
    let refusal = refusal_of(&client);

    let outcome = request_menu(&mut client).expect("request a menu with the press serial");

    assert_eq!(
        outcome, refusal,
        "a release must not renew a press older than the limit: expected popup_done and unchanged keyboard focus"
    );
}

#[test]
fn release_of_another_button_does_not_revive_a_press() {
    let running = start_popup_compositor("popup-other-button").expect("start headless compositor");
    let mut client = client_under_pointer(&running).expect("map a window under the pointer");
    client
        .press_button(&running, RIGHT_BUTTON)
        .expect("press the right button and keep it down");
    client
        .press_button(&running, LEFT_BUTTON)
        .expect("press the left button");
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the left button");
    sleep(PAST_THE_PRESS_LIFETIME);
    running
        .release_pointer_button(RIGHT_BUTTON)
        .expect("release the right button");
    client.settle().expect("receive the button releases");
    let refusal = refusal_of(&client);

    let outcome = request_menu(&mut client).expect("request a menu with the left press serial");

    assert_eq!(
        outcome, refusal,
        "the release of another button must not renew the expired press: expected popup_done and unchanged keyboard focus"
    );
}

#[test]
fn release_delivered_to_another_client_does_not_revive_a_key_press() {
    let running = start_popup_compositor("popup-other-release").expect("start headless compositor");
    let mut holder = client_under_pointer(&running).expect("map a window under the pointer");
    holder
        .press_button(&running, LEFT_BUTTON)
        .expect("press a button and keep it down");
    let mut typist = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that takes keyboard focus");
    typist
        .press_key(&running)
        .expect("press a key in the focused client");
    sleep(PAST_THE_PRESS_LIFETIME);
    running
        .release_pointer_button(LEFT_BUTTON)
        .expect("release the button held on the first window");
    typist.settle().expect("receive keyboard events");
    let refusal = refusal_of(&typist);

    let outcome = request_menu(&mut typist).expect("request a menu with the key press serial");

    assert_eq!(
        outcome, refusal,
        "a button release must not renew an expired key press: expected popup_done and unchanged keyboard focus"
    );
}
