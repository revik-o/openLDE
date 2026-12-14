approve

follow-up:
1. crates/compositor/tests/headless.rs:11 breaks ADR-0026 when the acceptance test starts its fixture. The fixture creates a socket directory under `CARGO_TARGET_TMPDIR` and leaves it behind after shutdown. Use the runtime-directory helper that removes the directory at teardown.
