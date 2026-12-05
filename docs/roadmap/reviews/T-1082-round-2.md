approve

follow-up:

1. crates/end_to_end_testing/tests/fake_compositor/surface_data.rs:76, KISS. When successive frames attach fresh buffers, the test compositor keeps their backing files open even after the client destroys the buffers.
