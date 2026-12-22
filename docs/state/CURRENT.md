Task: T-1059 (scenario_runner: QEMU scenarios end to end)
Branch: task/T-1059-* (worktree target/worktrees/T-1059); lead on main
Step: 24 tasks merged this session (last T-1165); T-1059 pipeline running
Last green commit: 3cca9baa
Next action: when T-1059 ends, read its review (acceptance 3 is a manual VM run), merge on core 10; then T-1060 (virtual input), T-1168. Switch account is T-2058 (M2, human request). T-1150 manual check goes to the human. Start tasks with .tools/lead/start_warm.sh <T-ID>
Blockers: T-1030 blocked (Q-0082 B). The human (2026-12-20): ONE CPU core (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-22 02:21 UTC by lead (claude-opus-5-5)
