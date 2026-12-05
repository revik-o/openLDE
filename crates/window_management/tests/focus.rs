use openlde_window_management::{WindowIdentifier, WindowList, WindowRecord, WindowState};

fn windows(entries: &[(u64, WindowState)]) -> WindowList {
    let mut list = WindowList::default();
    for &(identifier, state) in entries {
        list.add(
            WindowRecord::builder()
                .identifier(WindowIdentifier::new(identifier))
                .title(format!("Window {identifier}"))
                .application_identifier("org.openlde.Focus")
                .state(state)
                .build(),
        );
    }
    list
}

#[test]
fn clicked_window_is_focused_and_raised() {
    let mut list = windows(&[(8, WindowState::Normal), (9, WindowState::Normal)]);
    let clicked = WindowIdentifier::new(8);
    assert!(
        list.focus(clicked),
        "clicking a live window should focus it"
    );
    assert_eq!(list.focused(), Some(clicked));
    let stacking: Vec<_> = list
        .bottom_to_top()
        .map(|record| record.identifier)
        .collect();
    assert_eq!(stacking, [WindowIdentifier::new(9), clicked]);
}

#[test]
fn closing_focused_window_focuses_the_next_in_stack() {
    let mut list = windows(&[
        (1, WindowState::Normal),
        (2, WindowState::Normal),
        (3, WindowState::Minimized),
    ]);
    let closing = WindowIdentifier::new(1);
    list.focus(closing);
    list.remove(closing);
    assert_eq!(list.focused(), Some(WindowIdentifier::new(2)));
}

#[test]
fn minimizing_the_last_visible_window_clears_focus() {
    let mut list = windows(&[(12, WindowState::Minimized), (13, WindowState::Normal)]);
    let current = WindowIdentifier::new(13);
    list.focus(current);
    assert_eq!(list.focused(), Some(current));
    assert!(list.set_state(current, WindowState::Minimized));
    assert_eq!(list.focused(), None);
}

#[test]
fn clicking_a_minimized_window_preserves_existing_focus() {
    let mut list = windows(&[(16, WindowState::Minimized), (17, WindowState::Normal)]);
    let current = WindowIdentifier::new(17);
    list.focus(current);
    assert!(!list.focus(WindowIdentifier::new(16)));
    assert_eq!(list.focused(), Some(current));
    assert_eq!(
        list.topmost().map(|record| record.identifier),
        Some(current)
    );
}
