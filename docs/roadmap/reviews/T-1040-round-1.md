changes required:
1. crates/compositor/src/xdg_shell_handler.rs:250 breaks the reviewer rule for untrusted clients. A client can commit an oversized viewport on a mapped server-decorated window with a small backing buffer. The viewport height feeds unchecked frame arithmetic at crates/compositor/src/window_registry.rs:110, and the viewport width drives the title-bar pixmap allocation at crates/shell_interface/src/title_bar_painter.rs:26. This can panic or exhaust the compositor's memory. Bound the compositor's arithmetic and allocations independently of the client's viewport dimensions.
2. crates/compositor/src/xdg_shell_handler.rs:250 breaks the brief's “Files that may change” clause. The normal toplevel commit path uses this change to size the window frame. Resolve Q-0080 by recording the scope extension in the brief.

follow-up:
1. crates/end_to_end_testing/src/single_pixel_buffer.rs:37 and crates/end_to_end_testing/src/window_objects.rs:24 omit protocol object cleanup in the test client. Repainting with the helper or closing and reopening viewport-enabled test windows on one connection accumulates single-pixel buffers or viewport objects until the connection closes.
