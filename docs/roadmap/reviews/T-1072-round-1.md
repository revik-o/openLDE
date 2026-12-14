changes required:
1. crates/compositor/tests/headless.rs:12 leaves the brief's recovery goal unverified. A client that connects and closes immediately still gets inserted, and the warning unit test passes an error directly to the reporter. The suite can pass if the listener logs the error and then stops accepting clients. Keep the disconnect test and cover one insertion error through the listener, followed by a client that receives the Wayland globals.
2. crates/compositor/src/client_insertion.rs:6 and crates/compositor/src/lib.rs:3 break the brief's Files that may change clause. Every accepted connection goes through the new module, and neither file is listed. Resolve Q-0073 with the lead to authorize the production files and update the brief's obsolete `RunningCompositor::signal` rename.

follow-up:
1. crates/compositor/tests/headless.rs:11 breaks ADR-0026's test socket rule. Each run leaves a directory under `CARGO_TARGET_TMPDIR` because the fixture uses `process_runtime_directory`. Use the runtime directory helper that removes the directory at teardown.
