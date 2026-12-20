Task: T-1150 (EGL BAD_SURFACE in nested mode)
Branch: task/T-1150-* (worktree target/worktrees/T-1150); lead on main
Step: T-1055 and T-1147 merged; T-1150 pipeline author -> implement -> enable -> review running
Last green commit: f1623cec
Next action: when T-1150 ends, read its review, merge on core 10; then T-1151, T-1152, T-1153, T-1154. Start tasks with .tools/lead/start_warm.sh <T-ID>
Blockers: T-1030 blocked (Q-0082 B). The human (2026-12-20): ONE CPU core (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-20 10:39 UTC by lead (claude-opus-5-5)
