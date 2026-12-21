Task: T-1157 (refactor: cursor argument name, scene assembly placement)
Branch: task/T-1157-* (worktree target/worktrees/T-1157); lead on main
Step: T-1055, T-1056, T-1147, T-1150 to T-1156 merged; T-1157 pipeline (implement, review) running
Last green commit: dadcb500
Next action: when T-1157 ends, read its review, merge on core 10; then T-1158 (implement, review), then T-1045 (author, implement, enable, review). T-1150 manual check goes to the human. Start tasks with .tools/lead/start_warm.sh <T-ID>
Blockers: T-1030 blocked (Q-0082 B). The human (2026-12-20): ONE CPU core (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-21 00:47 UTC by lead (claude-opus-5-5)
