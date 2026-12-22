Task: T-1171 (virtual input refusals) and T-1169 (guest agent), two pipelines
Branch: task/T-1171-* and task/T-1169-* (worktrees under target/worktrees); lead on main
Step: 29 tasks merged this session (last T-1062); T-1171 and T-1169 pipelines running
Last green commit: c3d63867
Next action: merge T-1171 and T-1169 after their reviews (T-1169 acceptance 2 is a manual scripts/nightly run); next T-1172, T-1170; then the M1 closing tasks T-1065 to T-1070. Q-0090 waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (taskset -c 2-13, nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only, no Codex, no agy
Updated: 2026-12-22 15:33 UTC by lead (claude-opus-5-5)
