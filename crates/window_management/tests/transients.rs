mod support;

use openlde_window_management::{DialogPlacement, Rectangle, WindowIdentifier, WindowList};
use support::{list_with_windows, record, stacked_identifiers};

fn rectangle((horizontal, vertical): (i32, i32), (width, height): (i32, i32)) -> Rectangle {
    Rectangle::builder()
        .width(width)
        .height(height)
        .x(horizontal)
        .y(vertical)
        .build()
}

fn windows() -> WindowList {
    let mut list = list_with_windows(&[1, 2, 3, 4]);
    list.set_parent(WindowIdentifier::new(2), WindowIdentifier::new(1));
    list.set_parent(WindowIdentifier::new(3), WindowIdentifier::new(1));
    list
}

fn dialogs_follow_parent(list: &WindowList) -> bool {
    list.bottom_to_top().count() == 4
        && list
            .bottom_to_top()
            .zip(expected_stacking())
            .all(|(record, expected)| record.identifier == expected)
}

fn expected_stacking() -> Vec<WindowIdentifier> {
    [4, 1, 2, 3]
        .into_iter()
        .map(WindowIdentifier::new)
        .collect()
}

#[test]
fn dialog_is_centred_on_parent() {
    let area = rectangle((0, 0), (1000, 800));
    let parent = rectangle((200, 100), (600, 400));
    assert_eq!(
        DialogPlacement::centred(parent, (200, 100), area),
        rectangle((400, 250), (200, 100)),
        "dialog must be centred on its parent"
    );
    let edge_parent = rectangle((900, 700), (200, 200));
    assert_eq!(
        DialogPlacement::centred(edge_parent, (300, 200), area),
        rectangle((700, 600), (300, 200)),
        "dialog must move inside the usable area near an edge"
    );
}

#[test]
fn dialog_stays_above_parent_when_parent_is_raised() {
    let mut list = windows();
    list.raise(WindowIdentifier::new(1));
    assert!(
        dialogs_follow_parent(&list),
        "raising a parent must keep its dialogs above it in their previous order"
    );
}

#[test]
fn dialog_stays_above_parent_when_parent_is_focused() {
    let mut list = windows();
    list.focus(WindowIdentifier::new(1));
    assert!(
        dialogs_follow_parent(&list),
        "focusing a parent must keep its dialogs above it in their previous order"
    );
}

#[test]
fn dialog_near_edge_is_kept_inside_usable_area() {
    let area = rectangle((0, 0), (1000, 800));
    let parent = rectangle((900, 700), (200, 200));
    assert_eq!(
        DialogPlacement::centred(parent, (300, 200), area),
        rectangle((700, 600), (300, 200)),
        "dialog must move inside the usable area near an edge"
    );
}

#[test]
fn parent_relationship_rejects_missing_windows_and_cycles() {
    let mut list = windows();
    let parent = WindowIdentifier::new(1);
    let child = WindowIdentifier::new(2);
    let missing = WindowIdentifier::new(99);
    assert!(
        list.set_parent(child, parent),
        "existing windows must accept a valid parent"
    );
    assert_eq!(
        list.parent_of(child),
        Some(parent),
        "parent lookup must return the assigned parent"
    );
    assert!(
        !list.set_parent(child, missing),
        "missing parents must be rejected"
    );
    assert!(
        !list.set_parent(missing, parent),
        "missing children must be rejected"
    );
    assert!(!list.set_parent(parent, child), "cycles must be rejected");
    assert!(
        !list.set_parent(parent, parent),
        "a window cannot parent itself"
    );
    assert_eq!(
        list.parent_of(child),
        Some(parent),
        "rejected changes must preserve the relationship"
    );
}

#[test]
fn linking_a_dialog_below_its_parent_puts_it_above() {
    let mut list = list_with_windows(&[2, 1]);
    list.set_parent(WindowIdentifier::new(2), WindowIdentifier::new(1));
    assert_eq!(
        stacked_identifiers(&list),
        [WindowIdentifier::new(1), WindowIdentifier::new(2)],
        "linking a dialog below its parent must put it above the parent"
    );
}

#[test]
fn linking_a_dialog_below_its_parent_keeps_its_own_dialogs_above_it() {
    let mut list = list_with_windows(&[2, 3, 1]);
    list.set_parent(WindowIdentifier::new(3), WindowIdentifier::new(2));
    list.set_parent(WindowIdentifier::new(2), WindowIdentifier::new(1));
    assert_eq!(
        stacked_identifiers(&list),
        [1, 2, 3].map(WindowIdentifier::new),
        "linking a dialog must put it above its parent and its own dialogs above it"
    );
}

#[test]
fn replacing_a_parent_keeps_its_dialogs_above() {
    let mut list = windows();
    list.add(record(1));
    assert_eq!(
        stacked_identifiers(&list),
        expected_stacking(),
        "replacing a parent must keep its dialogs above it in their previous order"
    );
}

#[test]
fn replacing_a_dialog_keeps_its_parent_link() {
    let mut list = windows();
    list.add(record(2));
    assert_eq!(
        list.parent_of(WindowIdentifier::new(2)),
        Some(WindowIdentifier::new(1)),
        "replacing a dialog must keep its parent link"
    );
}
