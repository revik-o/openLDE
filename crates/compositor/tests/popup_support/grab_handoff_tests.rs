use openlde_compositor::RunningCompositor;

use super::grab_expiry_tests::{RIGHT_BUTTON, client_under_pointer};
use super::{FocusClient, LEFT_BUTTON, destroy_popup, newest_geometry, start_popup_compositor};

const BESIDE_THE_OTHER_WINDOW_AND_MENU: (i32, i32) = (8, 80);

type Outcome = (usize, Option<&'static str>);

const GRANTED: Outcome = (0, Some("menu"));
const REFUSED: Outcome = (1, Some("window"));

fn client_whose_window_is_clicked_after_a_menu_closed(
    running: &RunningCompositor,
) -> Option<FocusClient> {
    let mut clicked = FocusClient::with_focused_window(running.socket_path())?;
    let geometry = newest_geometry(running)?;
    let (x, y) = BESIDE_THE_OTHER_WINDOW_AND_MENU;
    let mut menu_owner = FocusClient::with_focused_window(running.socket_path())?;
    menu_owner.press_key(running)?;
    let menu = menu_owner.request_popup(("first menu", true))?;
    menu_owner.settle()?;
    (menu_owner.dismissed_popups() == 0).then_some(())?;
    running
        .move_pointer_to(f64::from(geometry.x + x), f64::from(geometry.y + y))
        .ok()?;
    destroy_popup(menu);
    menu_owner.settle()?;
    clicked.press_button(running, LEFT_BUTTON)?;
    running.release_pointer_button(LEFT_BUTTON).ok()?;
    clicked.settle()?;
    Some(clicked)
}

fn request_with(client: &mut FocusClient, serial: Option<u32>) -> Option<Outcome> {
    let dismissed_before = client.dismissed_popups();
    client.use_press_serial(serial);
    let menu = client.request_popup(("menu", true))?;
    client.settle()?;
    let outcome = (
        client.dismissed_popups() - dismissed_before,
        client.focus_history().last().copied().flatten(),
    );
    destroy_popup(menu);
    client.settle()?;
    Some(outcome)
}

fn outcomes_after_releasing((name, released): (&str, u32)) -> Option<[Outcome; 3]> {
    let running = start_popup_compositor(name).ok()?;
    let mut client = client_under_pointer(&running)?;
    client.press_button(&running, RIGHT_BUTTON)?;
    let older_press = client.latest_press_serial();
    client.press_button(&running, LEFT_BUTTON)?;
    let latest_press = client.latest_press_serial();
    let release = client.release_button(&running, released)?;
    Some([
        request_with(&mut client, older_press)?,
        request_with(&mut client, Some(release))?,
        request_with(&mut client, latest_press)?,
    ])
}

#[test]
fn click_that_closes_a_menu_lets_the_window_it_reaches_open_one() {
    let running = start_popup_compositor("popup-handoff").expect("start headless compositor");
    let mut client = client_whose_window_is_clicked_after_a_menu_closed(&running)
        .expect("close one client's menu and click the other client's window");
    let press = client.latest_press_serial();

    let outcome = request_with(&mut client, press).expect("request a menu with the click serial");

    assert_eq!(
        outcome, GRANTED,
        "the window reached by the click must get its grabbing popup: expected no popup_done and keyboard focus on the menu"
    );
}

#[test]
fn a_release_is_paired_with_the_press_of_its_own_button() {
    let outcomes = [
        ("popup-release-older", RIGHT_BUTTON),
        ("popup-release-latest", LEFT_BUTTON),
    ]
    .map(|scene| {
        outcomes_after_releasing(scene).expect("press right then left, release one and request")
    });

    assert_eq!(
        outcomes,
        [[REFUSED, REFUSED, GRANTED], [REFUSED, GRANTED, REFUSED]],
        "requests use the right press, release and left press serials; only the left press is recorded, so releasing right leaves its release serial refused, and releasing left makes its release serial open the one grab of the left press"
    );
}
