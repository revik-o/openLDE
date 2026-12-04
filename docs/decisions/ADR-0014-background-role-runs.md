# ADR-0014: Roles run in the background and the lead waits in short steps

Date: 2026-12-04 · Status: accepted

## Context
The lead drives the task loop by starting other roles, but each CLI limits how long one shell command may run (Claude Code: 10 minutes).

## Decision
`scripts/run_role --background <role> <task>` starts a detached run and prints its id; `scripts/run_role --wait <id>` returns within nine minutes with the result or `still running`. Results and logs live in `target/agent_sessions/`, the cost ledger in `docs/state/sessions.log`.

## Consequences
Works the same in all three CLIs. A crashed background run is detected through its process id.

## Alternatives
Foreground calls only: time out on real tasks.
