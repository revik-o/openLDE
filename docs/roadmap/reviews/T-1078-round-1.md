approve

follow-up:

1. `crates/compositor/tests/remap_client_support/mod.rs:76` clears configure events after the null-buffer commit. Acceptance test 2 proves that the following empty commit receives a configure. It would also pass if the compositor sent an extra configure during unmap, the timing issue described in the brief’s notes. Assert that the null-buffer commit receives no configure.
2. `docs/decisions/ADR-0043-remap-test-forgets-the-recorded-mode.md:1` duplicates an identifier that `main` assigned to the largest-mode decision while this branch was open. Renumber this decision and update the index entry when merging so the acceptance-test decision has a unique identifier.
