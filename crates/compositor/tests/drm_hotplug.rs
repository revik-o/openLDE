use openlde_compositor::connector_changes;

fn names(connectors: &[&str]) -> Vec<String> {
    connectors.iter().copied().map(String::from).collect()
}

fn appeared_and_disappeared(lit: &[&str], connected: &[&str]) -> (Vec<String>, Vec<String>) {
    let changes = connector_changes(&names(lit), &names(connected));
    (changes.appeared, changes.disappeared)
}

#[test]
fn a_newly_connected_connector_appears() {
    assert_eq!(
        appeared_and_disappeared(&["eDP-1"], &["eDP-1", "HDMI-A-1"]),
        (names(&["HDMI-A-1"]), names(&[])),
        "only the plugged in monitor must appear and nothing may disappear"
    );
}

#[test]
fn an_unplugged_connector_disappears() {
    assert_eq!(
        appeared_and_disappeared(&["eDP-1", "DP-2"], &["eDP-1"]),
        (names(&[]), names(&["DP-2"])),
        "only the unplugged monitor must disappear and nothing may appear"
    );
}

#[test]
fn an_unchanged_set_changes_nothing() {
    assert_eq!(
        appeared_and_disappeared(&["eDP-1", "HDMI-A-1"], &["HDMI-A-1", "eDP-1"]),
        (names(&[]), names(&[])),
        "a change event without a change must not light any screen again"
    );
}

#[test]
fn a_swapped_monitor_disappears_and_appears() {
    assert_eq!(
        appeared_and_disappeared(&["eDP-1", "DP-1"], &["eDP-1", "DP-2"]),
        (names(&["DP-2"]), names(&["DP-1"])),
        "the new monitor must appear and the old one must disappear"
    );
}

#[test]
fn a_different_monitor_on_the_same_port_disappears_and_appears() {
    assert_eq!(
        appeared_and_disappeared(&["HDMI-A-1 aaaa"], &["HDMI-A-1 bbbb"]),
        (names(&["HDMI-A-1 bbbb"]), names(&["HDMI-A-1 aaaa"])),
        "another monitor on the same port must be dropped and lit again"
    );
}
