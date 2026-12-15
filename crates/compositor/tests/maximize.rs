mod background_support;
mod maximize_support;
mod shell_events_support;

use maximize_support::{
    FLOATING_CONTENT, bar_height, break_click_chain, drag_area_point, dragged,
    early_request_configures, further_along, observed, open_maximize_desktop, title_bottom_point,
};
use openlde_end_to_end_testing::DecorationMode;

const BEYOND_DISTANCE: i32 = 8;
const WITHIN_DISTANCE: i32 = 3;
const BELOW_THE_BAR: i32 = 2;

#[test]
fn maximize_button_configures_maximized_size() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let floating = desktop.frame().expect("read the floating frame");
    let filling = desktop.usable_area().expect("read the output size");

    desktop
        .click_maximize_button()
        .expect("click the maximize button");
    let maximized = desktop.observe_once_shown((true, Some(filling)));
    desktop
        .click_maximize_button()
        .expect("click the maximize button again");
    let restored = desktop.observe_once_shown((false, Some(floating)));

    assert_eq!(
        (maximized, restored),
        (observed(true, filling), observed(false, floating)),
        "((configured maximized, frame), configured size) after a first and a second click on the maximize button of a window framed at {floating:?} on the usable area {filling:?}: the first must maximize it, the second restore it"
    );
}

#[test]
fn double_click_on_title_toggles_maximized() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let start = desktop.frame().expect("read the floating frame");
    let filling = desktop.usable_area().expect("read the output size");

    let followed = desktop
        .drag_after_slow_click(drag_area_point(start))
        .expect("click the title bar, then press it 600 ms later and drag");
    let slow = desktop.settled();
    break_click_chain();
    let floating = dragged(start);
    let (x, y) = drag_area_point(floating);
    let distant = desktop
        .settled_after_clicks((x, y), (x + BEYOND_DISTANCE, y))
        .expect("click twice too far apart");
    break_click_chain();
    let slowly = desktop
        .settled_after_slow_clicks((x, y))
        .expect("click twice, 600 ms apart");
    break_click_chain();
    desktop
        .click_twice((x, y), (x + WITHIN_DISTANCE, y))
        .expect("double click the title bar");
    let maximized = desktop.observe_once_shown((true, Some(filling))).0;
    let top = drag_area_point(filling);
    desktop
        .click_twice(top, top)
        .expect("double click the maximized title bar");
    let restored = desktop.observe_once_shown((false, Some(floating))).0;

    let unchanged = (false, Some(floating));
    assert_eq!(
        (followed, slow, distant, slowly, maximized, restored),
        (
            floating,
            unchanged,
            unchanged,
            (unchanged, 0),
            (true, Some(filling)),
            unchanged
        ),
        "(frame while the second slow press is held and dragged, then (configured maximized, frame) after it, after two clicks {BEYOND_DISTANCE} px apart, after two stationary clicks 600 ms apart, paired with the number of configures carrying maximized during them, after a double click {WITHIN_DISTANCE} px apart and after a second double click): the slow press must start a move, and only the double clicks within 400 ms and 4 px may toggle the window"
    );
}

#[test]
fn client_maximize_request_is_honoured() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let floating = desktop.frame().expect("read the floating frame");
    let filling = desktop.usable_area().expect("read the output size");

    desktop
        .client
        .request_maximize(&desktop.window)
        .expect("ask to be maximized");
    let maximized = desktop.observe_once_shown((true, Some(filling)));
    desktop
        .client
        .request_unmaximize(&desktop.window)
        .expect("ask to be restored");
    let restored = desktop.observe_once_shown((false, Some(floating)));
    let early = early_request_configures(&desktop.running);

    assert_eq!(
        (maximized, restored, early),
        (
            observed(true, filling),
            observed(false, floating),
            Some((0, 1))
        ),
        "(((configured maximized, frame), configured size) after set_maximized, the same after unset_maximized, (configures before the first commit, after it) of a new toplevel sending both requests): the requests must maximize and restore, and before the first commit only the initial configure may answer them"
    );
}

#[test]
fn restore_before_commit_then_maximize_keeps_the_floating_size() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let floating = desktop.frame().expect("read the floating frame");
    let filling = desktop.usable_area().expect("read the output size");
    let inside = (filling.width, filling.height - bar_height());
    desktop
        .client
        .commit_window_geometry(&desktop.window, FLOATING_CONTENT)
        .expect("set the floating window geometry");
    desktop
        .client
        .request_maximize(&desktop.window)
        .expect("ask to be maximized");
    desktop.observe_once_shown((true, Some(filling)));
    desktop
        .client
        .commit_window_geometry(&desktop.window, inside)
        .expect("set the maximized window geometry");

    desktop
        .client
        .request_remaximize(&desktop.window)
        .expect("ask to be restored and maximized again at once");
    let again = desktop.observe_once_shown((true, Some(filling)));
    desktop
        .client
        .request_unmaximize(&desktop.window)
        .expect("ask to be restored");
    let restored = desktop.observe_once_shown((false, Some(floating)));

    assert_eq!(
        (again, restored),
        (observed(true, filling), observed(false, floating)),
        "(((configured maximized, frame), configured size) after a restore and a maximize sent before the client committed the restore, the same after a final restore): the final configure must carry the floating size of {floating:?}, not the maximized one"
    );
}

#[test]
fn drag_then_click_on_a_maximized_title_does_not_restore() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let filling = desktop.usable_area().expect("read the output size");
    desktop
        .client
        .request_maximize(&desktop.window)
        .expect("ask to be maximized");
    desktop.observe_once_shown((true, Some(filling)));
    let press = drag_area_point(filling);

    let held = desktop.drag_from(press);
    desktop.click(press).expect("click where the drag started");
    let clicked = desktop.settled();

    assert_eq!(
        (held, clicked),
        (Some(filling), (true, Some(filling))),
        "(frame while dragging the maximized title bar, (configured maximized, frame) after one click at the press point): a drag ends any double click, so the window must stay maximized"
    );
}

#[test]
fn click_then_press_and_drag_does_not_restore() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let filling = desktop.maximize_by_request().expect("ask to be maximized");
    let configured_before = desktop.window.maximized_configures().len();
    let press = drag_area_point(filling);

    desktop.click(press).expect("click the maximized title bar");
    let held = desktop.press_move_release(press, further_along(press));
    let released = desktop.settled();
    let unmaximized_configures = desktop.unmaximized_configures_since(configured_before);

    assert_eq!(
        (held, released, unmaximized_configures),
        (Some(filling), (true, Some(filling)), 0),
        "(frame while the second press is held and dragged, (configured maximized, frame) after its release, configures without the maximized state since the first click): a press that drags is not a double click, so the window must stay maximized and never be configured unmaximized"
    );
}

#[test]
fn press_released_off_the_title_is_not_a_click() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let filling = desktop.maximize_by_request().expect("ask to be maximized");
    let configured_before = desktop.window.maximized_configures().len();
    let press = title_bottom_point(filling);
    let over_content = (press.0, press.1 + BELOW_THE_BAR);

    desktop
        .press_move_release(press, over_content)
        .expect("press the title bar and release over the content");
    desktop
        .click(press)
        .expect("click the title bar where the press started");
    let clicked = desktop.settled();
    let unmaximized_configures = desktop.unmaximized_configures_since(configured_before);

    assert_eq!(
        (clicked, unmaximized_configures),
        ((true, Some(filling)), 0),
        "((configured maximized, frame), configures without the maximized state) after a press on the title bar released {BELOW_THE_BAR} px lower over the content and then one click: the release off the title bar made no click, so the window must stay maximized"
    );
}

#[test]
fn switching_a_maximized_window_to_client_decorations_fills_the_usable_area() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let filling = desktop.usable_area().expect("read the output size");
    let whole = (filling.width, filling.height);
    let below_bar = (filling.width, filling.height - bar_height());
    desktop
        .client
        .request_maximize(&desktop.window)
        .expect("ask to be maximized");
    desktop.observe_once_shown((true, Some(filling)));

    desktop
        .client
        .request_decoration_mode(&desktop.window, DecorationMode::ClientSide)
        .expect("switch to client-side decorations");
    let undecorated = desktop.observe_once_configured(whole);
    desktop
        .client
        .request_decoration_mode(&desktop.window, DecorationMode::ServerSide)
        .expect("switch back to server-side decorations");
    let decorated = desktop.observe_once_configured(below_bar);

    assert_eq!(
        (undecorated, decorated),
        (
            ((true, Some(filling)), Some(whole)),
            observed(true, filling)
        ),
        "(((configured maximized, frame), configured size) after switching a maximized window to client-side decorations, the same after switching back): without a title bar the content must fill the usable area {filling:?}, with one it must give the bar its height again"
    );
}

#[test]
fn focus_loss_during_the_second_press_does_not_restore() {
    let mut desktop = open_maximize_desktop().expect("map a server-side window");
    let filling = desktop.usable_area().expect("read the output size");
    let press = drag_area_point(filling);
    let (released, unmaximized_configures) = desktop
        .maximized_after_click_press_and_focus_loss(press)
        .expect("click, press again and lose the host focus");

    assert_eq!(
        (released, unmaximized_configures),
        ((true, Some(filling)), 0),
        "((configured maximized, frame), configures without the maximized state) after a click, a second press within 400 ms and a host focus loss that released the held button: a release the compositor synthesizes is no click, so the window must stay maximized"
    );
}
