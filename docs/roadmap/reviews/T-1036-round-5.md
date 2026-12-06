approve

follow-up:

1. `crates/end_to_end_testing/src/source_payload.rs:20` limits the brief’s test byte-transfer API. When a test transfers more than a pipe buffer and dispatches both clients on one thread, the source blocks before the receiver can drain the pipe.
2. `crates/end_to_end_testing/src/selection_protocol_macro.rs:76` misses Wayland object cleanup in the test client. When a test replaces selections on one connection, discarded offers and cancelled sources stay live until disconnect.
