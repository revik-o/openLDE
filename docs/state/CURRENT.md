Task: T-1172 (runner keeps last good output) and T-1170 (desktop background follows ADR-0029), two pipelines
Branch: task/T-1172-* and task/T-1170-* (worktrees under target/worktrees); lead on main
Step: 31 tasks merged this session (last T-1171); T-1172 and T-1170 running
Last green commit: be398594
Next action: merge T-1172 and T-1170 after their reviews (VM acceptance runs are manual); then the M1 closing tasks T-1065 to T-1070. Q-0090 waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (taskset -c 2-13, nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only, no Codex, no agy
Updated: 2026-12-22 17:51 UTC by lead (claude-opus-5-5)
