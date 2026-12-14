mod clipboard_support;
mod support;
mod temporary_compositor;

use clipboard_support::{Applications, COPIED, PLAIN_TEXT, Selection};

#[test]
fn copied_text_is_offered_to_focused_client() {
    let mut applications = Applications::open("clipboard-copy").expect("open two applications");

    let (offered, received) = applications
        .paste_after_focusing_target(&Selection::Clipboard)
        .expect("copy in one application and focus the other");

    assert_eq!(
        offered,
        vec![PLAIN_TEXT.to_owned()],
        "the focused client was not offered the copied mime type alone"
    );
    assert_eq!(
        received.as_deref(),
        Some(COPIED),
        "the focused client did not receive the copied bytes through the pipe"
    );
}

#[test]
fn primary_selection_is_shared() {
    let mut applications = Applications::open("clipboard-primary").expect("open two applications");

    let (offered, received) = applications
        .paste_after_focusing_target(&Selection::Primary)
        .expect("select in one application and focus the other");

    assert_eq!(
        offered,
        vec![PLAIN_TEXT.to_owned()],
        "the focused client was not offered the primary selection mime type alone"
    );
    assert_eq!(
        received.as_deref(),
        Some(COPIED),
        "the focused client did not receive the primary selection bytes through the pipe"
    );
}

#[test]
fn unfocused_client_is_not_offered_the_selection() {
    let selection = Selection::Clipboard;
    let mut applications =
        Applications::open("clipboard-unfocused").expect("open two applications");

    applications
        .copy_from_source(&selection)
        .expect("copy in the clicked window");
    applications
        .wait_until(|applications| !applications.source_offered(&selection).is_empty())
        .expect("wait for the offer to the focused client");
    applications.settle().expect("let a stray offer arrive");

    assert_eq!(
        applications.source_offered(&selection),
        vec![PLAIN_TEXT.to_owned()],
        "the focused client was not offered its own selection, so the check below proves nothing"
    );
    assert_eq!(
        applications.target_offered(&selection),
        Vec::<String>::new(),
        "a client without keyboard focus was offered the selection"
    );
}
