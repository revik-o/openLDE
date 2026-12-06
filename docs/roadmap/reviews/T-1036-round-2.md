changes required:

1. `crates/compositor/src/selection_handlers.rs:39` breaks the brief’s focus requirement and the primary-selection protocol. When the user selects text in one terminal and clicks another, the old client gets `wl_keyboard.leave` without the required `selection(NULL)`. A trace with two nested `foot` terminals confirmed that the old client kept its offer after the focus change.
2. `crates/compositor/src/compositor_state.rs:79` breaks the brief’s requirement to offer the current selection to the focused client. When a window first acquires its selection devices after gaining keyboard focus, Smithay registers the devices without sending either current offer. With both selections active, a client that bound both devices after `wl_keyboard.enter` completed two Wayland round trips without receiving an offer.
3. `crates/compositor/src/selection_handlers.rs:37` breaks the brief’s copy-and-paste requirement for untrusted clients. When focus moves and Smithay relays malformed MIME metadata from the current source, decoding can expand the string beyond the outgoing event size limit. The pinned Wayland backend disconnects the receiving client when it cannot serialize the offer. Validate source metadata before relaying it.

follow-up:

1. `crates/end_to_end_testing/src/source_payload.rs:20` limits the brief’s test byte-transfer API. When a test shares a payload larger than a pipe buffer and dispatches both clients on the same thread, the source blocks before the receiver can drain the pipe.
2. `crates/end_to_end_testing/src/selection_protocol_macro.rs:76` misses Wayland object cleanup in the test client. When a test replaces selections on one connection, the fixture retains previous offers and cancelled sources until disconnect.
