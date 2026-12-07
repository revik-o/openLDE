approve

follow-up:
1. crates/session/src/main.rs:107 `serve` waits only for SIGTERM in the headless case: if the headless compositor thread ends early (it returns an error or panics), `openlde --headless` stays alive with a dead socket until SIGTERM and then exits 1 with `Unavailable`. Only a compositor bug reaches this, not a client or the use the brief describes. A follow-up should make `RunningCompositor::run_until` accept the `Thread` loop (wait for the shutdown source or the thread's end, then stop) in the compositor crate, which this brief kept out of scope; `serve` and `wait_for` in `main.rs` then go away.
2. crates/session/src/main.rs:110 `wait_for` turns every calloop error (event loop creation, inserting the signal source, running) into `CompositorError::Unavailable`, so the logged `failure while running the headless compositor: Unavailable` does not say what failed. That goes away with item 1.
