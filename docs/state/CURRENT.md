Task: T-1062 (nightly) and T-1171 (virtual input refusals), two pipelines
Branch: task/T-1062-* and task/T-1171-* (worktrees under target/worktrees); lead on main
Step: 28 tasks merged this session (last T-1168); T-1062 and T-1171 pipelines running
Last green commit: e74757bc
Next action: merge T-1062 and T-1171 after their reviews (T-1062 acceptance is a manual nightly run); next T-1169, T-1172, T-1170; then the M1 closing tasks T-1065 to T-1070. Q-0090 waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (taskset -c 2-13, nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only, no Codex, no agy
Updated: 2026-12-22 15:10 UTC by lead (claude-opus-5-5)
