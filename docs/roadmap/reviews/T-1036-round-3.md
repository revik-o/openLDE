changes required:

1. `crates/compositor/src/selection_metadata.rs:27` breaks the brief’s requirement to offer the current selection to the focused client. When a Wayland client modifies a published source’s MIME metadata, Smithay reads the updated values for the next offer. The compositor validates only at publication, so metadata that fails event serialization can still disconnect the receiving client. Validate the metadata that both protocols actually forward.
2. `crates/compositor/src/selection_focus.rs:34` breaks the brief’s requirement to offer the current selection to the focused client. When a focused client binds a selection device and maps another of its windows in the same dispatch, the same-client focus change records the new device as known before it receives an offer. A check with two windows on one connection confirmed that the new devices missed both selections.

follow-up:

1. `crates/end_to_end_testing/src/source_payload.rs:20` limits the brief’s test byte-transfer API. When a test transfers more than a pipe buffer and dispatches both clients on the same thread, the source blocks before the receiver can drain the pipe.
2. `crates/end_to_end_testing/src/selection_protocol_macro.rs:76` misses Wayland object cleanup in the test client. When a test replaces selections on one connection, previous offers and cancelled sources remain live until disconnect.
