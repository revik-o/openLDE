changes required:

1. crates/compositor/src/host_following.rs:30 breaks the brief's host-loss goal and acceptance test 1. When the Wayland host stops while `openlde --nested` has a window open, the nested process exits after writing 40 `Broken pipe` lines to stderr. `scripts/check` fails at `crates/session/tests/nested_session.rs:220`. Stop retrying the dead host connection and keep the stderr regression test enabled.
