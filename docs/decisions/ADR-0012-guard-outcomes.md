# ADR-0012: Integrity failures are rescued and reset, process failures are reported

Date: 2026-12-04 · Status: accepted

## Context
The plan's `run_role` rejects results that change tests, protected files or `app-refs/`, or leave a stale baton, and the plan says unexplained work is never trusted.

## Decision
`scripts/guard_role_result` runs after every role. Integrity failures (protected file, `app-refs/`, implementer test edit, deleted test, fewer `#[test]` functions) move the work to a `rescue/<time>-<role>` branch and reset the branch to the start commit. Process failures (red check, stale baton) are recorded in the ledger and left for the next session, whose `resume-session` repairs them first.

## Consequences
Rule breaking never survives; honest mistakes do not throw away a whole session.

## Alternatives
Reset on every failure: loses good work to a stale baton.
