---
name: lead-autonomy-claude-only
description: "As lead, pick tasks freely, merge approved work straight to main, use only Claude models while Codex and Antigravity are unavailable"
metadata:
  node_type: memory
  type: feedback
  originSessionId: b2204b89-9783-4c89-82b6-37fd3b3e7d12
  modified: 2026-12-09T16:37:47.300Z
---

On 2026-12-09 the user said: merging approved tasks into `main` is fine (as in earlier sessions); the lead may choose and run any tasks it wants ("fully AI assisted project"); Codex and Antigravity are unavailable, so every role uses Claude models (Opus reviews Sonnet, recorded under Q-0028 with no end date).

**Why:** the user wants the best lightweight, modern Linux DE built with as little hand-holding as possible.

**How to apply:** start a task with `scripts/lead_task start --worktree <T-ID>` (without the flag it switches the main checkout to the task branch); don't ask before starting the next task or merging an approved one; run roles from inside each task's worktree (`target/worktrees/T-XXXX/scripts/run_role`) with `OPENLDE_SAME_VENDOR_REVIEW=Q-0028` for reviewers; still keep [[limit-parallel-role-runs]] and [[cpu-cap-when-user-works]]; never commit on main while a role run is going (its guard reads main's HEAD when started from main).

On 2026-12-10 (Q-0059 A) the user allowed Gemini through Antigravity for every role while Claude's weekly limit lasted, until 2026-12-13 03:00 UTC, with the lead reading each diff and compositor-thread or renderer tasks kept for a Claude review. After that date Claude-only applies again. `scripts/run_role` picks the first unlimited tool in `.agents/roles.toml` (Codex first for implementers), so pass `--candidate claude:<model>` unless the user allows others. If Claude hits a weekly limit again, ask before using Gemini.

The lead's pipeline and merge scripts are in `.tools/lead/` (not in git); always merge main into a task branch with `merge_main.sh <T-ID>`; when it stops on `tasks.json`, run `resolve_merge.sh <worktree path>` (main's tasks plus the branch's changed and new ones; state files resolved as merge_main does). Branch question numbers collide: renumber to the next free Q-number on main before merging.

On 2026-12-13 the user said Codex and Antigravity (`agy`) are available again. Use them: let `scripts/run_role` pick vendors (no `--candidate claude:`), so Codex or Gemini review Claude's work across vendors; keep `--candidate claude:` only for compositor-thread or renderer reviews when the other vendor is weaker there, or when a vendor is limited.
