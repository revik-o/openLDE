use openlde_window_management::{WindowIdentifier, WindowList, WindowRecord, WindowState};
use proptest::collection::vec as sequence;
use proptest::prelude::*;
use std::collections::BTreeSet;

fn record(identifier: u64) -> WindowRecord {
    WindowRecord::builder()
        .identifier(WindowIdentifier::new(identifier))
        .title("Terminal")
        .application_identifier("org.gnome.Console")
        .build()
}

fn list_with_windows(numbers: &[u64]) -> WindowList {
    let mut list = WindowList::default();
    numbers
        .iter()
        .copied()
        .for_each(|number| list.add(record(number)));
    list
}

fn stacked_identifiers(list: &WindowList) -> Vec<WindowIdentifier> {
    list.bottom_to_top()
        .map(|window| window.identifier)
        .collect()
}

fn expected_identifiers(numbers: &[u64]) -> Vec<WindowIdentifier> {
    numbers.iter().copied().map(WindowIdentifier::new).collect()
}

fn stacked_states(list: &WindowList) -> Vec<(WindowIdentifier, WindowState)> {
    list.bottom_to_top()
        .map(|window| (window.identifier, window.state))
        .collect()
}

#[test]
fn added_window_is_listed_on_top() {
    let mut list = WindowList::default();
    list.add(record(1));
    list.add(record(7));
    let top = list.topmost();
    assert!(
        top.is_some(),
        "adding a window must expose a topmost window"
    );
    let top = top.unwrap();
    assert_eq!(top.identifier, WindowIdentifier::new(7));
    assert_eq!(top.title, "Terminal");
    assert_eq!(top.application_identifier, "org.gnome.Console");
    assert_eq!(list.bottom_to_top().count(), 2);
}

#[test]
fn removed_window_leaves_others_in_order() {
    let mut list = WindowList::default();
    list.add(record(1));
    list.add(record(2));
    list.add(record(3));
    let removed = list.remove(WindowIdentifier::new(2));
    assert!(
        removed.is_some(),
        "removing an existing window must return its record"
    );
    assert_eq!(removed.unwrap().identifier, WindowIdentifier::new(2));
    let identifiers: Vec<_> = list
        .bottom_to_top()
        .map(|record| record.identifier)
        .collect();
    assert_eq!(
        identifiers,
        vec![WindowIdentifier::new(1), WindowIdentifier::new(3)]
    );
}

#[test]
fn raised_window_moves_to_top_leaving_others_in_order() {
    let mut list = list_with_windows(&[1, 2, 3, 4]);
    assert!(
        list.raise(WindowIdentifier::new(2)),
        "raising a present window must return true"
    );
    assert_eq!(
        stacked_identifiers(&list),
        expected_identifiers(&[1, 3, 4, 2])
    );
    assert_eq!(
        list.topmost().map(|window| window.identifier),
        Some(WindowIdentifier::new(2))
    );
    assert!(
        !list.raise(WindowIdentifier::new(99)),
        "raising an absent window must return false"
    );
    assert_eq!(
        stacked_identifiers(&list),
        expected_identifiers(&[1, 3, 4, 2])
    );
}

#[test]
fn setting_window_state_keeps_stacking_order() {
    let mut list = list_with_windows(&[1, 2, 3]);
    assert!(
        list.set_state(WindowIdentifier::new(2), WindowState::Maximized),
        "setting state on a present window must return true"
    );
    assert!(
        list.set_state(WindowIdentifier::new(3), WindowState::Minimized),
        "setting minimized state on a present window must return true"
    );
    assert!(
        !list.set_state(WindowIdentifier::new(99), WindowState::Fullscreen),
        "setting state on an absent window must return false"
    );
    assert_eq!(
        stacked_states(&list),
        vec![
            (WindowIdentifier::new(1), WindowState::Normal),
            (WindowIdentifier::new(2), WindowState::Maximized),
            (WindowIdentifier::new(3), WindowState::Minimized),
        ]
    );
    assert!(
        list.set_state(WindowIdentifier::new(2), WindowState::Fullscreen),
        "updating state on a present window must return true"
    );
    assert_eq!(
        stacked_states(&list),
        vec![
            (WindowIdentifier::new(1), WindowState::Normal),
            (WindowIdentifier::new(2), WindowState::Fullscreen),
            (WindowIdentifier::new(3), WindowState::Minimized),
        ]
    );
}

#[test]
fn repeated_add_replaces_record_and_moves_it_to_top() {
    let mut list = list_with_windows(&[1, 2, 3]);
    let replacement = WindowRecord::builder()
        .identifier(WindowIdentifier::new(1))
        .title("Editor")
        .application_identifier("org.gnome.TextEditor")
        .state(WindowState::Fullscreen)
        .build();
    list.add(replacement);
    assert_eq!(stacked_identifiers(&list), expected_identifiers(&[2, 3, 1]));
    let top = list.topmost().unwrap();
    assert_eq!(top.identifier, WindowIdentifier::new(1));
    assert_eq!(top.title, "Editor");
    assert_eq!(top.application_identifier, "org.gnome.TextEditor");
    assert_eq!(top.state, WindowState::Fullscreen);
}

proptest! {
    #[test]
    fn stacking_order_stays_a_permutation_after_any_operations(
        operations in sequence((0_u8..4, 0_u64..12, 0_u8..4), 1..100)
    ) {
        let mut list = WindowList::default();
        let mut present = BTreeSet::new();
        for (operation, number, state) in operations {
            let identifier = WindowIdentifier::new(number);
            match operation {
                0 => { list.add(record(number)); present.insert(identifier); },
                1 => { list.remove(identifier); present.remove(&identifier); },
                2 => { list.raise(identifier); },
                3 => {
                    let window_state = match state {
                        0 => WindowState::Normal,
                        1 => WindowState::Maximized,
                        2 => WindowState::Minimized,
                        _ => WindowState::Fullscreen,
                    };
                    list.set_state(identifier, window_state);
                },
                _ => {},
            }
            let ordered: Vec<_> = list.bottom_to_top().map(|record| record.identifier).collect();
            let actual: BTreeSet<_> = ordered.iter().copied().collect();
            prop_assert_eq!(ordered.len(), actual.len(), "stacking order must not contain duplicates");
            prop_assert_eq!(actual, present.clone(), "stacking order must contain exactly the live windows");
        }
    }
}
