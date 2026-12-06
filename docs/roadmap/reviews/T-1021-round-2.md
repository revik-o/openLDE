changes required:

1. `crates/compositor/src/xdg_shell_handler.rs:123` breaks the brief’s per-window mode contract and ADR-0020. When a server-decorated window destroys its decoration object as it hides and then remaps without one, the initial configure hook restores `ServerSide` before Smithay’s destruction callback clears the saved policy. A headless client confirmed that the remapped window reports `ServerSide` even though it received no decoration configure. Restore the policy after Smithay has processed decoration destruction for that commit.

follow-up:

1. `crates/end_to_end_testing/src/window_dispatch.rs:50` breaks the test-client behavior documented at `docs/architecture/crates/end_to_end_testing.md:56`. Opening a default `NotNegotiated` window still binds the decoration manager, so the test fixture cannot exercise the documented unbound-client path. Bind the manager only when a window requests negotiation, or document the distinction between binding the manager and creating a decoration object.
