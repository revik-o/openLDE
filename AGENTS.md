---
description: openLDE agent instructions; every agent reads this first.
---

# openLDE agent instructions

## Mission

openLDE is a Wayland desktop environment written in Rust on Smithay, licensed GPL-3.0-only. One
process holds the compositor, dock, start menu, popups, splash screens and overview; the
compositor thread never waits for anything. The approved plan is `docs/plan.md`. How the desktop
looks is defined by the design exports in `app-refs/`, which are read-only for every agent.
Architecture lives in `docs/architecture/`, decisions in `docs/decisions/`.

## Code rules

Every rule below is enforced by `scripts/check`; the reviewer judges only what a tool cannot.

1. No comments in source code, not even doc comments; no `#` comments in scripts. Explanations
   go to the crate page in `docs/architecture/crates/`, unfinished work goes to
   `docs/roadmap/tasks.json`, never a TODO.
2. Full English names for everything: `window_manager`, never `wm`. The denylist is
   `tools/code_style_check/naming.toml`; clippy rejects one and two letter names.
3. No paths in code. Import every item with `use` and write its own name: `HashMap`, never
   `std::collections::HashMap`, `take(...)`, never `mem::take(...)`. Clashing names get a
   descriptive alias: `use std::fmt::Result as FormatResult`.
4. DRY: jscpd and cargo-dupes fail on copied code. Reuse or extract a helper.
5. KISS: functions at most 40 lines, cognitive complexity 10, nesting 4, 3 parameters.
6. Single responsibility: files at most 300 lines, one public type per file, crates depend only
   along `tools/code_style_check/allowed_dependencies.toml`.
7. Builder style: a struct with 3 or more fields derives `bon::Builder`; call sites read
   `Type::builder().field(value).build()`.
8. Chain style: iterator and stream chains over index loops; events are a subscription followed
   by operators: `source.subscribe().filter(...).map(...)`.
9. No `unsafe`, no `unwrap`, `expect`, `panic!` or indexing outside tests. An exception needs
   `#[expect(lint, reason = "...")]` and the reviewer's approval.
10. A change to a `pub` item changes the crate page's `public-interface` block in the same
    commit: `cargo run -q -p code_style_check -- --print-interface <crate>` prints it.

## Commands

| Command | Does |
| --- | --- |
| `scripts/check` | Everything, fastest first: format, style, clippy, tests, duplicates, licences, smoke |
| `scripts/test [filter]` | Unit and integration tests only |
| `scripts/run_nested` | Runs the DE as a window inside the current session |
| `scripts/run_vm_scenario <name>` | Runs `tests/scenarios/<name>.toml` in the QEMU virtual machine |
| `scripts/run_role <role> <task>` | Starts a role headless with the first available model |
| `scripts/check_agent_tools` | Confirms each CLI loads this file and the skills |

## State

| File | Holds |
| --- | --- |
| `docs/state/CURRENT.md` | The baton: task, branch, step, last green commit, next action |
| `docs/roadmap/tasks.json` | Every task with status, dependencies, acceptance tests, routing |
| `docs/roadmap/briefs/T-XXXX.md` | The contract for one task |
| `docs/state/journal/YYYY-MM-DD.md` | Append-only log of what was tried and why it failed |
| `docs/state/QUESTIONS.md` | Questions for the human, answered inline |
| `docs/state/STEER.md` | Directions from the human; the lead turns them into tasks |
| `docs/decisions/`, `docs/research/` | Decision records and research notes with sources |

Only the lead edits `tasks.json`; other roles change only a task's `status`.

## Session protocol

1. Start: follow the `resume-session` skill. Read the baton, `git status` and the last 20
   commits, run `scripts/check`. Anything red is fixed first.
2. During: commit after every green step; rewrite the baton at each step boundary.
3. Before compaction a hook appends a checkpoint to the journal; afterwards reread the baton.
4. End: follow the `close-session` skill. Checks green or reset to the last green commit;
   update `tasks.json`, the baton and the journal; commit; exit.
5. Crash recovery: a dirty tree the baton does not explain moves to a `rescue/<date>` branch
   and the step restarts from the last green commit. Unexplained work is never trusted.
6. Tests only grow. Acceptance tests change only through a decision record.

## Definition of done

- `scripts/check` is green.
- The reviewer answered `approve`.
- The crate page and its `public-interface` block are current.
- `tasks.json`, the baton and the journal are updated.
- One squash commit per task: `T-0123: <title>`.

## Asking the human

Add the question to `docs/state/QUESTIONS.md` with the date, the options and your
recommendation, then continue with another task. Never wait.

## Never

- Force-push, rebase, amend or otherwise rewrite history.
- Edit `app-refs/`, `AGENTS.md`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `REUSE.toml`,
  `tools/code_style_check/`, `.agents/hooks/` or the adapters; `.agents/protected_paths` lists
  them all. Rule changes need the human's approval through `docs/state/QUESTIONS.md`.
- Edit tests as an implementer.
- Add a dependency whose licence `deny.toml` does not allow.
- Delete files outside the repository or use `sudo`.

## Canary

AGENTS-LOADED-7F3A
