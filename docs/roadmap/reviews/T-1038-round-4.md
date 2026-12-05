changes required:

1. crates/end_to_end_testing/src/registry_watch.rs:30 leaves round 3 item 2 unresolved for the brief’s `TestClient::outputs()` query. A `SurfaceSession` can outlive its `TestClient` and keep the Wayland connection open. If the session reads a hotplug event after the client is dropped, the output registry forwards it to the abandoned queue. The queued event owns the registry state, which owns the queue, so both survive even after the session disconnects. Keep the queue drainable for the connection’s lifetime or track registry changes without forwarding them to a queue.
