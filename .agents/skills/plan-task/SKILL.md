---
name: plan-task
description: Lead skill for writing a task brief, the contract between test author, implementer and reviewer. Use before any task starts.
---

# Plan a task

A brief is a contract. The test author, the implementer and the reviewer all judge against it.
Write it to `docs/roadmap/briefs/<id>.md`:

```markdown
# <id>: <title>

Goal: <one sentence a user or developer would notice>

Milestone: M<n>. Depends on: <ids>. Crate: <crate>. Size: small | medium | large.

## Files that may change
- crates/<crate>/src/<file>.rs
- docs/architecture/crates/<crate>.md

The baton, the journal and, when the task may add a dependency, `Cargo.lock` are always allowed
and never listed.

## Public interface
Written as the call sites will read, builder style:
`WorkspaceStrip::builder().output_width(1920).gap(16).build()`
`strip.offset_for(progress) -> f64`

## Acceptance tests
1. `crates/<crate>/tests/<topic>.rs::<test_name>`: <behaviour it proves>
2. `tests/scenarios/<name>.toml`: <what the frames must show>

## Manual check
<what the human verifies on real hardware, or "none">

## Notes
<links to research notes, decisions, niri or Smithay code to read>
```

Rules for a good brief:

- One task is one session: about 300 changed lines at most. Split anything bigger.
- List every file that may change. The implementer may touch nothing else.
- Acceptance tests describe behaviour, not implementation details.
- Every public signature follows the code rules: full names, builders for 3+ fields.
- Add the task to `docs/roadmap/tasks.json` with the same id, acceptance tests and files.
