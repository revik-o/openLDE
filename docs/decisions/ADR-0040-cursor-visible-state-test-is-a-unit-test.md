# ADR-0040: T-1101's visible-state test is a unit test

Date: 2026-12-10 · Status: accepted · Amends the acceptance tests of T-1101

## Context
T-1101 acceptance test 2, `destroyed_cursor_surface_changes_the_visible_state`, was planned in
`crates/compositor/tests/cursor.rs`. It checks that destroying a client's cursor surface changes
`VisibleState`, the value the compositor compares to decide whether a screen needs a new frame.
`VisibleState` is private, and the brief allowed no change to the public interface, so an
integration test cannot observe it (Q-0056).

## Decision
The test lives at
`crates/compositor/src/visible_state/tests.rs::destroyed_cursor_surface_changes_the_visible_state`.
Its assertion is unchanged. Acceptance test 1, which checks the pixels under the pointer from
outside, stays in `tests/cursor.rs`.

## Consequences
The compositor's public interface stays as small as it was. The visible behaviour, the default
arrow returning, is still pinned from outside by test 1.

## Alternatives
A public query for the visible state (Q-0056 B): it would add an interface that only a test
uses.
