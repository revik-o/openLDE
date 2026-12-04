# M0 manual checklist

Build: branch `milestone/m0-foundation` · Requested: 2026-12-04 · Expected time: 60 minutes

How to start: `git switch milestone/m0-foundation`, then run the commands in the table from the
repository root. Milestone 0 has no desktop yet, so this checklist reviews the setup instead of
hardware.

| # | Check | Expected | Result | Note |
| --- | --- | --- | --- | --- |
| 1 | `scripts/check` | Twelve stages print `ok`, the last line is `scripts/check: green` (the first run installs cargo-dupes, cargo-deny and reuse) | | |
| 2 | `scripts/check_agent_tools` | claude, codex and agy each show `canary yes`, `skills yes`, `session start hook yes` (costs a few cents per tool) | | |
| 3 | Read `AGENTS.md` | The ten code rules say what you asked for: no comments, full names, no paths, DRY, KISS, single responsibility, builders, chains | | |
| 4 | Read `clippy.toml` and `tools/code_style_check/naming.toml` | The limits (40 lines, complexity 10, nesting 4, 3 parameters, 300-line files) and the abbreviation denylist suit you; agents cannot change them later | | |
| 5 | Add `// note` to any `.rs` file, run `cargo run -q -p code_style_check`, then undo it | The comment is reported with its line; tests in `tools/code_style_check/tests/` show the other rules | | |
| 6 | Read `.agents/roles.toml` | Big models lead and review, mid and small models write code, the reviewer's vendor differs from the implementer's | | |
| 7 | Skim `docs/roadmap/tasks.json` M1 and M2 (or `jq '.tasks[] | select(.milestone=="M1") | .title' docs/roadmap/tasks.json`) | Tasks are small, in a sensible order, each with acceptance tests; nothing you expect is missing | | |
| 8 | Read the briefs in `docs/roadmap/briefs/` | Each is a clear contract: goal, files, interface in builder style, tests | | |
| 9 | Read `docs/decisions/README.md` | You agree with the sixteen decisions, especially ADR-0004 (Smithay from git), ADR-0005 (iced as the default bet), ADR-0016 (crate graph) | | |
| 10 | Answer the questions in `docs/state/QUESTIONS.md` | Each has an answer; Q-0001 approves or lists changes | | |
| 11 | `scripts/run_nested` | Prints `nothing to run yet` and exits 1: the compositor starts in M1 | | |

Demo video: none for M0.

To start the loop after approval: delete `docs/state/STOP`, then run `scripts/agent_loop.sh`,
preferably on the machine chosen in Q-0005.
