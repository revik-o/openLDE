Task: T-1173 (nightly partial logs) and T-1175 (theme tokens in the scenario check), two pipelines
Branch: task/T-1173-* and task/T-1175-* (worktrees under target/worktrees); lead on main
Step: 36 tasks merged this session (last T-1174)
Last green commit: f22eeaa3
Next action: merge T-1173 and T-1175; then T-1066 (dependency upgrade), T-1067 to T-1070. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13, split pipelines 2-7 and merges 8-13 (nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-22 21:07 UTC by lead (claude-opus-5-5)
