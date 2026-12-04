---
name: write-decision
description: Lead skill. Template for an architecture decision record in docs/decisions/.
---

# Decision record

Write `docs/decisions/ADR-<four digit number>-<short-title>.md`, numbered after the highest
existing record:

```markdown
# ADR-0007: <decision as a short sentence>

Date: YYYY-MM-DD · Status: accepted | proposed | superseded by ADR-00xx

## Context
<the forces and constraints; link research notes>

## Decision
<what we do, stated so an agent can follow it>

## Consequences
<what gets easier, what gets harder, what to watch>

## Alternatives
<each option considered and why it lost>
```

A record is never edited after acceptance except its status line. Changing a decision means a
new record that supersedes the old one. Changes to code rules or acceptance tests need the
human's approval through `docs/state/QUESTIONS.md` before the record is accepted.
