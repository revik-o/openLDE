changes required:

1. `crates/compositor/src/seat_handler.rs:57` breaks the brief’s requirement to update both selection devices whenever keyboard focus changes. With both selections still owned, closing the last mapped window and opening another on the same Wayland connection yields a keyboard enter without either selection offer. Smithay skips `focus_changed` when focus clears, so both selection devices still consider the returning client focused and suppress the new offers. A Wayland trace confirmed the missing offers.

follow-up:

1. `crates/end_to_end_testing/src/source_payload.rs:20` limits the brief’s byte-transfer test API. When a test transfers more than a pipe buffer with both clients dispatched on the same thread, the source blocks in `write_all` before the receiving client can drain the pipe.
2. `crates/end_to_end_testing/src/selection_protocol_macro.rs:76` misses Wayland object cleanup. When a test replaces a selection repeatedly on one connection, previous offers and cancelled sources stay alive until disconnect, retaining protocol objects and old payloads.
3. `docs/architecture/crates/end_to_end_testing.md:42` breaks the review checklist’s crate documentation requirement. When a reader looks up the selection methods, the crate page describes their implemented bodies as stubs. The extra closing fence at line 258 also leaves an unmatched code fence.
