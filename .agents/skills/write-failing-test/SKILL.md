---
name: write-failing-test
description: Test author skill. Where tests live, how they are named, property tests, and the scenario file format for end-to-end tests.
---

# Write failing tests

## Where tests live

| Kind | Location | Runs |
| --- | --- | --- |
| Public behaviour of a crate | `crates/<crate>/tests/<topic>.rs` | `scripts/test` |
| Private helpers | `crates/<crate>/src/<module>/tests.rs`, declared `#[cfg(test)] mod tests;` | `scripts/test` |
| Snapshot of shell UI | `crates/shell_interface/tests/snapshots/` with approved PNGs | `scripts/test` |
| End-to-end | `tests/scenarios/<name>.toml` | `scripts/run_vm_scenario <name>` |

Implementers may not edit any of these paths; the hooks block it.

## Naming and shape

- Test names are sentences of behaviour: `three_finger_swipe_moves_strip_with_fingers`.
- One behaviour per test. Arrange with builders, act once, assert on public results.
- The code rules apply to tests too: no comments, full names, no paths. `unwrap` and `expect`
  are allowed only inside `#[test]` functions.
- Prefer property tests (`proptest`) for layout math, parsers and state machines: state the
  invariant, for example "a window never leaves its output after any sequence of moves".

## Making it fail for the right reason

- Add only the signatures the test needs, returning a neutral value such as `0.0`,
  `Vec::new()` or `Default::default()`, so the test compiles and fails on its assertion.
- Never use `todo!()` or `unimplemented!()`: clippy denies them.
- Mark every new acceptance test `#[ignore = "<id>: failing until implemented"]`, with the
  task id, so the branch stays green and `scripts/check` passes after your commit.
- Run `scripts/test <test_name> -- --ignored` and copy each failure message into your
  report: every new test must fail on its assertion, not on a panic in setup.
- The lead removes the `ignore` attributes once the implementer is done; a task cannot be
  marked done while any test still carries its id (`scripts/check_roadmap`).

## Scenario format

```toml
name = "workspace_swipe"
description = "A three finger swipe moves to the next workspace and follows the fingers"
theme = "light"
output = { width = 1920, height = 1080, scale = 1.0 }

[[step]]
action = "launch"
application = "foot"

[[step]]
action = "touchpad_swipe"
fingers = 3
delta_x = -480.0
duration_milliseconds = 200
release = false

[[step]]
action = "capture"
name = "mid_swipe"
expect_reference = "app-refs/DE.png"

[[step]]
action = "expect"
property = "workspace_strip_offset"
equals = 480.0
```
