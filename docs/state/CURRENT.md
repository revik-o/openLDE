Task: T-1061 (scenario: Super+Return opens the terminal in the VM)
Branch: task/T-1061-* (worktree target/worktrees/T-1061); lead on main
Step: 26 tasks merged this session (last T-1060); T-1061 pipeline running
Last green commit: befee710
Next action: when T-1061 ends, read its review (acceptance 1 is a manual VM run), merge on core 10; then T-1062 (nightly), T-1169, T-1171, T-1168. Q-0090 waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief
Blockers: T-1030 blocked (Q-0082 B). The human (2026-12-20): ONE CPU core (taskset -c 10, nice 19), one pipeline at a time; Claude agents only, no Codex, no agy
Updated: 2026-12-22 11:50 UTC by lead (claude-opus-5-5)
