changes required:

1. crates/end_to_end_testing/src/object_queue.rs:124 breaks the brief’s session cleanup goal. When a session is dropped while another thread calls `global_interfaces()` on the same client, the drop can read both sync replies after the query flushes and before it prepares to read. The query then polls an idle socket indefinitely. Coordinate reads during cleanup with the client’s roundtrips.
2. crates/end_to_end_testing/tests/fake_compositor/surface_data.rs:24 breaks the reviewer’s compositor leak rule. If a client disconnects after creating a toplevel and before its initial commit, the stored `XdgSurface` holds the `WlSurface` in its object data, and the `WlSurface` holds the `SurfaceData` that stores the `XdgSurface`. The fixture retains both objects after disconnect. Break the cycle in the fixture.

follow-up:

1. crates/end_to_end_testing/src/output_events.rs:24 creates a temporary queue outside the brief’s session and window scope. An output update read by another queue between the final output roundtrip and releasing the output objects can leave an event on the abandoned query queue.
2. crates/end_to_end_testing/tests/test_client.rs:35 exercises opening and mapping a window. Add a regression test that drops a client with a window event pending to verify that its window queue is released. Both acceptance tests named in the brief pass.
3. crates/end_to_end_testing/src/surface_session.rs:81 leaves the buffer live after committing it. A `wl_buffer.release` sent after session teardown can still reach its former queue if the client later reads the connection. Cover events generated after teardown in a separate task.
