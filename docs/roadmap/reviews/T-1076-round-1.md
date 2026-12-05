changes required:

1. crates/end_to_end_testing/src/test_client.rs:40 breaks the brief’s `outputs()` behavior for callers sharing a `TestClient`. When one query reads the other’s `wl_display.sync` reply after the waiting query checks for pending work and before it prepares to read, the waiting query can poll indefinitely on an idle socket. A debugger-controlled run reproduced the hang with concurrent `outputs()` calls after hotplug. Coordinate roundtrips on the shared connection while retaining the queue-free registry.
2. crates/end_to_end_testing/src/window_queue.rs:39 breaks the brief’s Files that may change clause. Opening a window now goes through a new global-binding path in files outside the list, and the acceptance fixture adds dependency changes. Have the lead resolve Q-0020 and Q-0021 so the brief reflects the authorized scope.
3. crates/end_to_end_testing/src/test_client.rs:47 breaks the brief’s Public interface clause. Both acceptance tests invoke the new public `TestClient::registry_states` method. Reconcile the integration-test hook with the interface requirement in Q-0020.

follow-up:

1. crates/end_to_end_testing/src/surface_session.rs:39 leaves a separate queue lifetime issue outside the registry scope. When a session is dropped before another call reads its `wl_shm.format` events, those events can retain the abandoned session queue after disconnect.
