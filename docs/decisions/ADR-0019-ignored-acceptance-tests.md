# ADR-0019: New acceptance tests start ignored and the lead enables them

Date: 2026-12-04 · Status: accepted

## Context
The test author writes failing tests before any code exists, but every commit must pass
`scripts/check`, and both the stop hook and `scripts/guard_role_result` reject a red tree. A
special mode that lets tests fail inside those guards would weaken them for one role.

## Decision
The test author marks each new acceptance test `#[ignore = "<id>: failing until implemented"]`
and shows that it fails with `scripts/test <filter> -- --ignored`. The implementer works with
`-- --include-ignored` and may not edit tests. When the implementer is done, the lead removes
the task's `ignore` attributes, runs `scripts/check` and commits `<id>: enable acceptance
tests` before the review. `scripts/check_roadmap` fails when a task is `done` while any test
still carries its id. Each role's last commit includes the rewritten baton, as the guard
requires.

## Consequences
Every commit on a task branch is green, and no guard has an exception. A stubbed
implementation still fails, at the latest when the lead enables the tests. Review sees the
enabled tests.

## Alternatives
A `--tests-may-fail` mode of `scripts/check` for the test author: rejected because it relaxes
the guards. Test author and implementer in one session: loses the independent test author.
