changes required:

1. crates/end_to_end_testing/src/surface_session.rs:47 breaks the brief’s late-event teardown goal. When the compositor stalls past the dropped session’s two-second cleanup deadline, the next registry query can read a late `wl_shm.format` into the abandoned session queue. A delayed bind left that queue alive even after disconnect.
2. crates/end_to_end_testing/src/window_queue.rs:56 breaks the KISS rule. When a test opens and closes windows on one client, the queue keeps strong copies of every closed window’s proxies and configuration until the client is dropped. After closing 12 windows and reading the destructor acknowledgements, all 12 toplevel states were still alive.

follow-up:

1. crates/end_to_end_testing/tests/fake_compositor/surface_data.rs:76, fixture robustness. When successive frames attach fresh buffers, the late-event fixture keeps each buffer’s backing file open even after the client destroys the buffer.
