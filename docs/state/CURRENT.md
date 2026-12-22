Task: T-1174 (one surface colour) and T-1173 (nightly partial logs), two pipelines
Branch: task/T-1174-* and task/T-1173-* (worktrees under target/worktrees); lead on main
Step: 35 tasks merged this session (last T-1176)
Last green commit: 39489187
Next action: merge T-1174 and T-1173; then T-1175 (theme tokens in the scenario check); then T-1066 (dependency upgrade), T-1067 to T-1070. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (taskset -c 2-13, nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-22 20:41 UTC by lead (claude-opus-5-5)
