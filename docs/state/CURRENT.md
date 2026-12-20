Task: T-1151 (capture renders each output source's own output)
Branch: task/T-1151-* (worktree target/worktrees/T-1151); lead on main
Step: T-1055, T-1147, T-1150 merged; T-1151 pipeline running
Last green commit: 631cf457
Next action: when T-1151 ends, read its review, merge on core 10; then write briefs for T-1152, T-1153, T-1154 and run them. T-1150 manual check (kitty in run_nested, no EGL BAD_SURFACE) goes to the human. Start tasks with .tools/lead/start_warm.sh <T-ID>
Blockers: T-1030 blocked (Q-0082 B). The human (2026-12-20): ONE CPU core (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-20 11:58 UTC by lead (claude-opus-5-5)
