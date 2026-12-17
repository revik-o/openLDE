---
name: never-share-target-dir-across-worktrees
description: Never point a worktree's builds at main's target/ (CARGO_TARGET_DIR); workspace crates collide and stale code gets linked
metadata:
  type: project
---
On 2026-12-16 batch subagents built from target/worktrees/batch-N with CARGO_TARGET_DIR=<main>/target. Cargo names a workspace crate's output the same from every checkout, and its freshness check compares source mtimes, so main's older sources treated the batch's `openlde_window_management` output as fresh. The T-1144 merge check then failed twice: 5 hotplug tests on the first run, and main didn't compile on a later rebuild. It looked like a regression but wasn't.
**Why:** it costs full checks and can hide or fake regressions.
**How to apply:** each worktree builds in its own target/. To warm one without copying 70 GB: `cp -al <main>/target/debug/{deps,build,.fingerprint}` into it, then delete every workspace crate's files from the copy (deps named after workspace package and target names, `.fingerprint/openlde_*`, `.fingerprint/code_style_check-*`, `build/openlde_*`). If main was polluted, delete main's `.fingerprint/openlde_*` and `code_style_check-*`. Related: [[cpu-cap-when-user-works]].
