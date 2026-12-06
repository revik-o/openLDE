changes required:

1. `crates/compositor/src/compositor.rs:150` breaks the untrusted-client rule. When an application publishes either selection and the headless compositor stops while the source is alive, the Smithay selection source’s display handle keeps the backend and its client sockets alive after the event loop exits. A shutdown check found two server-side socket descriptors still open after both clients closed, for each protocol. The same check without publishing a selection left zero sockets open.

follow-up:

1. `crates/end_to_end_testing/src/source_payload.rs:20` limits the brief’s test byte-transfer API. When a test transfers more than a pipe buffer and dispatches both clients on the same thread, the source blocks before the receiver can drain the pipe.
2. `crates/end_to_end_testing/src/selection_protocol_macro.rs:76` misses Wayland object cleanup in the test client. When a test replaces selections on one connection, previous offers and cancelled sources remain live until disconnect.
