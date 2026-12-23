---
name: no-gemini-use-claude-subagents
description: "Never use agy or Codex (2026-12-20); run Claude roles as in-session subagents"
metadata:
  type: feedback
---
On 2026-12-16 the user said to forget about Gemini and use Claude models instead.
**Why:** Gemini's quota ran out mid-review and `agy` hung for 40+ minutes with empty logs instead of exiting; the user noticed the idle runs.
**How to apply:** never let `scripts/run_role` pick `agy`. When the `claude` CLI hits its weekly limit (run_role's `.tools/vendor_limits.json`), run reviewers (and other Claude roles) as Agent-tool subagents in the lead's session (`model: opus` for reviewers, `sonnet` for writers), each given the role prompt from `.agents/roles/<role>.md` and the worktree path. Codex may still implement. Related: [[lead-autonomy-claude-only]].

On 2026-12-16 Codex (gpt-6.1-terra, via run_role) also failed as implementer. Its sandbox can't write /run/user/1000 or the worktree's git metadata, so compositor tests can't start, and it left work uncommitted (T-1148: no attempt; T-1145: partial). Until that's fixed, implement with Sonnet subagents and review with Opus subagents (Claude on Claude, allowed under Q-0028).

On 2026-12-20 the user repeated: Codex and agy (antigravity) are both unavailable; use only Claude agents (Sonnet subagents implement, Opus subagents review).
