changes required:
1. crates/session/src/log_bridge.rs:49 breaks the compositor’s no-wait rule. If a nested host disconnects while the title-bar worker is recording font-shaping traces with `OPENLDE_LOG=trace`, the compositor can block on the bridge’s process-wide mutex while the worker updates or prunes the table.
2. crates/session/src/log_bridge.rs:105 breaks the reviewer’s client-input safety rule. With `OPENLDE_LOG=trace`, repainting client-supplied window titles can produce repeated font-shaping records for each title. Once a title has caused a drop, the bridge can retain its formatted text for the life of the session, so distinct titles can grow the table without bound.
3. docs/architecture/crates/session.md:92 breaks the crate-documentation checklist. When a nested session loses its host, `main.rs` allows five identical dependency records per second and ADR-0047 permits six `Broken pipe` lines in the test. The crate page still lists one for both limits.

follow-up:
1. crates/session/tests/nested_session.rs:222 leaves the session startup wiring untested. When the nested host disconnects, the upper-bound assertion can pass even if no `wayland-backend` record reaches either standard error or the session log. The direct bridge tests bypass `main`.
