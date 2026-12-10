approve

follow-up:
1. docs/architecture/crates/compositor.md:69: the new `wayland-backend 0.3.17` sentence is spliced between `"All input is an InputAction ..."` and its `: a key (XKB key code, state and time), a pointer motion ...` list of `InputAction` variants, leaving `: a key ...` attached to `"against a later wayland-backend that reports errors"` when a reader reads the paragraph; move the `wayland-backend 0.3.17` note after `still held.`.
2. docs/roadmap/briefs/T-1123.md:16: the brief's `Acceptance tests` section still names `crates/compositor/tests/shortcuts.rs::terminal_switch_is_delivered_when_flushing_clients_fails` without noting its amendment by ADR-0042 (unlike `docs/roadmap/tasks.json:3518` and `docs/roadmap/briefs/T-1101.md:21`), reached when a reader compares the brief against `tasks.json` and the test suite.
