mod client_support;
mod cursor_outputs_support;
mod screens_support;
mod temporary_compositor;

use client_support::exchange_with_compositor;
use cursor_outputs_support::badged_cursor_across_seam;

#[test]
fn a_hidden_cursor_tree_leaves_every_output_while_its_surfaces_are_kept() {
    let (_running, mut client, _window) = badged_cursor_across_seam("cursor-badge-hidden", (24, 0))
        .expect("set a cursor with a badge over a window on the second output");
    let shown = (client.cursor_outputs(), client.cursor_badge_outputs());

    client
        .hide_cursor()
        .expect("hide the cursor with set_cursor(NULL)");
    exchange_with_compositor(&mut client).expect("receive the events of that request");

    assert_eq!(
        (
            shown,
            (client.cursor_outputs(), client.cursor_badge_outputs())
        ),
        (
            (vec!["TEST-1".to_owned()], vec!["TEST-2".to_owned()]),
            (Vec::new(), Vec::new())
        ),
        "as ((root, badge) shown, (root, badge) hidden): a hidden cursor is drawn on no output, \
         so every surface of its tree must receive wl_surface.leave"
    );
}
