# ADR-0018: The agent loop runs on the human's workstation

Date: 2026-12-04 · Status: accepted

## Context
The plan recommends a dedicated machine for unattended agents. In Q-0005 the human chose to run
them on the workstation, as the human's own user, to watch the desktop take shape.

## Decision
Agents run in this checkout as the human's user. The hooks block edits and deletes outside the
repository, `sudo`, history rewriting and changes to protected files; `scripts/guard_role_result`
checks every role session afterwards. Agents push only `main` of `origin`, and only after
`scripts/check` is green. Budgets are the vendors' subscription limits, reported weekly in the
journal (Q-0007).

## Consequences
Agents can read the human's home directory and use the human's SSH key for `git push`; prompts
and the hooks are the only limits on that. Moving to a virtual machine later needs only a clone,
the CLIs signed in, and `scripts/ensure_tools`.

## Alternatives
A dedicated virtual machine or user account: safer, declined for now.
