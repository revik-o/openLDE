changes required:

1. `crates/session/src/main.rs:58` breaks the brief’s SIGTERM exit requirement. If the user cancels startup while the host Wayland compositor is unresponsive, winit is still initializing and the calloop source cannot consume the blocked SIGTERM. In a Wayland host probe, the process was still running two seconds after SIGTERM and exited with code 0 only after the host resumed. Make startup cancellable while it waits for the host.

follow-up:

1. `crates/compositor/src/nested_backend.rs:67` leaves the nested socket bound if a library caller sends the `RunningCompositor` to a worker and drops it there before `run_until`. The worker checks its own thread-local slot, so connections still succeed until the starting thread exits. Acceptance test 3 exercises the main-thread lifecycle used by the CLI.
