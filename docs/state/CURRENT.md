Task: T-1055 (ext-image-copy-capture for whole outputs)
Branch: task/T-1055-ext-image-copy-capture (worktree target/worktrees/T-1055); lead on main
Step: pipeline author -> enable -> implement -> review running (claude CLI, Sonnet writes, Opus reviews)
Last green commit: 09c58f20 (scripts/check green at 7a66afe4's parent; lint change checked by style stage)
Next action: when the T-1055 pipeline ends, read its review; merge with scripts/lead_task merge on core 10; then T-1147, then T-1150 (briefs written)
Blockers: T-1030 blocked (Q-0082 B, waits for the dock). The human (2026-12-20): ONE CPU core for everything (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-20 by lead (claude-opus-5-5)
