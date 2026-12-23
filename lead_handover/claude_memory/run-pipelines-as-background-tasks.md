---
name: run-pipelines-as-background-tasks
description: Start each lead pipeline as its own background Bash task; never watch detached runs with a pgrep loop
metadata:
  node_type: memory
  type: feedback
  originSessionId: 61657d6b-b6d8-4774-b765-2a9254418f3d
  modified: 2026-12-13T05:25:01.945Z
---

Start each task's pipeline (`.tools/lead/claude_pipeline.sh <T-ID> <stages...>`) as its own `run_in_background` Bash call, so its end notifies the lead.

**Why:** on 2026-12-13 a `while pgrep -f "claude_pipeline.sh T-11"` watcher matched its own command line and waited forever. Both pipelines had stopped 85 minutes earlier on a red main, and the user noticed the idle time before the lead did.

**How to apply:**
- Don't detach runs with `&` and then poll them.
- If a watcher is unavoidable, match on a pid file instead of the command text.
- Run `scripts/check` before committing roadmap edits on main; a red stage there stops every running role. Judge `scripts/check_roadmap` by its exit status, never by `tail -1`: its errors print above the summary line (T-1130 slipped through that way).

Related: [[lead-autonomy-claude-only]].

On 2026-12-16/17 subagents started `until ! pgrep -f "scripts/check"` watchers. Each matched its own command line and looped for 1.5–2 hours after its agent had finished; the user noticed. Every subagent prompt must now say: run checks in the foreground or as one run_in_background command; never start a pgrep, sleep or until watcher loop; nothing may keep running after the final report.

Stage order for a fresh task: `author implement enable review`. `enable` runs the full check, so it fails if it comes before `implement` (2026-12-20, T-1055 lost 30 min that way).
