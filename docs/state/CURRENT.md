Task: T-1168 (headless cursor skips a refused dmabuf); T-1061 approved, waits for a VM rerun
Branch: task/T-1168-* (worktree target/worktrees/T-1168); T-1061 worktree kept; lead on main
Step: 26 tasks merged this session (last T-1060); T-1168 pipeline running
Last green commit: befee710
Next action: T-1061 review approves on condition that open_terminal and type_in_terminal rerun green; QEMU egl-headless fails while another user holds the active seat0 session (render node ACL), so rerun when this user is active again, then merge. Meanwhile T-1168, then T-1169, T-1171, T-1062. Q-0090 waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (taskset -c 2-13, nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only, no Codex, no agy
Updated: 2026-12-22 14:31 UTC by lead (claude-opus-5-5)
