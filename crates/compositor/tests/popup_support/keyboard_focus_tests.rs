use super::{FocusClient, destroy_popup, start_popup_compositor};

#[test]
fn menu_opened_in_the_flush_that_destroys_the_previous_menu_keeps_keyboard_focus() {
    let running = start_popup_compositor("popup-menu-bar").expect("start headless compositor");
    let mut client = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that has keyboard focus");
    client
        .press_key(&running)
        .expect("press a key before opening a menu");
    let first = client
        .request_popup(("first menu", true))
        .expect("request the first menu");
    client.settle().expect("open the first menu");
    assert_eq!(
        client.focus_history().last(),
        Some(&Some("first menu")),
        "the first grabbing menu must have keyboard focus"
    );

    destroy_popup(first);
    let _second = client
        .request_popup(("second menu", true))
        .expect("request the second menu");
    client.settle().expect("replace the menu in one flush");

    let history = client.focus_history();
    assert_eq!(
        history.last(),
        Some(&Some("second menu")),
        "the last keyboard enter must be for the new menu with no leave after it, got {history:?}"
    );
}

#[test]
fn destroying_a_popup_surface_does_not_move_keyboard_focus() {
    let running = start_popup_compositor("popup-destroyed").expect("start headless compositor");
    let mut client = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that has keyboard focus");
    let tooltip = client
        .request_popup(("tooltip", false))
        .expect("request a popup without a grab");
    client
        .press_key(&running)
        .expect("press a key before opening a menu");
    let first = client
        .request_popup(("first menu", true))
        .expect("request the first menu");
    client.settle().expect("open the first menu");
    destroy_popup(first);
    client.settle().expect("close the first menu");
    client
        .press_key(&running)
        .expect("press a key before opening a menu");
    let _menu = client
        .request_popup(("second menu", true))
        .expect("request the second menu");
    client.settle().expect("open the second menu");
    let before = client.focus_history();
    assert_eq!(
        before.last(),
        Some(&Some("second menu")),
        "the second grabbing menu must have keyboard focus"
    );

    destroy_popup(tooltip);
    client.settle().expect("destroy the popup without a grab");

    assert_eq!(
        client.focus_history(),
        before,
        "destroying a popup surface must not move keyboard focus"
    );
}

#[test]
fn closing_the_last_grabbing_menu_gives_keyboard_focus_back_to_the_window_at_once() {
    let running = start_popup_compositor("popup-menu-closed").expect("start headless compositor");
    let mut client = FocusClient::with_focused_window(running.socket_path())
        .expect("map a window that has keyboard focus");
    client
        .press_key(&running)
        .expect("press a key before opening a menu");
    let menu = client
        .request_popup(("first menu", true))
        .expect("request the menu");
    client.settle().expect("open the menu");
    assert_eq!(
        client.focus_history().last(),
        Some(&Some("first menu")),
        "the grabbing menu must have keyboard focus"
    );

    destroy_popup(menu);
    client.settle().expect("close the menu");

    let history = client.focus_history();
    assert_eq!(
        history.last(),
        Some(&Some("window")),
        "the window must get keyboard focus back without a key press, got {history:?}"
    );
}
