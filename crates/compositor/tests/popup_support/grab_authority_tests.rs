use openlde_compositor::RunningCompositor;

use super::{FocusClient, destroy_popup, start_popup_compositor};

fn client_after_a_closed_menu(running: &RunningCompositor) -> Option<FocusClient> {
    let mut client = FocusClient::with_focused_window(running.socket_path())?;
    client.press_key(running)?;
    let menu = client.request_popup(("first menu", true))?;
    client.settle()?;
    destroy_popup(menu);
    client.settle()?;
    Some(client)
}

#[test]
fn grab_with_the_press_serial_of_a_closed_menu_is_refused() {
    let running = start_popup_compositor("popup-stale-press").expect("start headless compositor");
    let mut client = client_after_a_closed_menu(&running).expect("open and close a grabbing menu");
    let before = client.focus_history();
    assert_eq!(
        (client.dismissed_popups(), before.last()),
        (0, Some(&Some("window"))),
        "the first menu must open and then give keyboard focus back to the window"
    );

    let _second = client
        .request_popup(("second menu", true))
        .expect("request a menu with the serial of the earlier press");
    client.settle().expect("send the request");

    assert_eq!(
        (client.dismissed_popups(), client.focus_history()),
        (1, before),
        "a stale press serial must get popup_done and leave keyboard focus"
    );
}

#[test]
fn press_delivered_to_one_client_does_not_authorize_the_grab_of_another() {
    let running = start_popup_compositor("popup-other-press").expect("start headless compositor");
    let mut intruder = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window for the client without a press");
    let mut recipient = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that takes keyboard focus");
    recipient
        .press_key(&running)
        .expect("press a key in the focused client");
    intruder.settle().expect("receive the keyboard leave");
    intruder.copy_press_serial_of(&recipient);
    let intruder_before = intruder.focus_history();
    let recipient_before = recipient.focus_history();
    assert_eq!(
        (intruder_before.last(), recipient_before.last()),
        (Some(&None), Some(&Some("window"))),
        "only the client that receives the key press must have keyboard focus"
    );

    let _menu = intruder
        .request_popup(("menu", true))
        .expect("request a menu with the serial of the other client's press");
    intruder.settle().expect("send the request");
    recipient.settle().expect("receive keyboard events");

    assert_eq!(
        (
            intruder.dismissed_popups(),
            intruder.focus_history(),
            recipient.focus_history()
        ),
        (1, intruder_before, recipient_before),
        "a press delivered to another client must not authorize the grab or move keyboard focus"
    );
}
