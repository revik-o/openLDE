approve

follow-up:
1. crates/compositor/tests/xdg_toplevels.rs:216 uses the shared fixture when the new remap test starts. The fixture leaves a socket directory under `CARGO_TARGET_TMPDIR` after the test exits, contrary to ADR-0026. Migrate the shared fixture to the temporary runtime directory helper.
